use crate::{error::AppError, state::AppState};
use axum::{
    extract::{FromRequestParts, Query, State},
    http::{header, request::Parts, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Redirect, Response},
    Json,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{Duration as ChronoDuration, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Type};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "staff_role", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum StaffRole {
    Staff,
    Manager,
    Admin,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct AuthUser {
    pub id: Uuid,
    pub employee_id: String,
    pub email: String,
    pub name: String,
    pub role: StaffRole,
    pub expected_daily_minutes: i32,
}

impl AuthUser {
    pub fn require_admin(&self) -> Result<(), AppError> {
        if self.role == StaffRole::Admin {
            Ok(())
        } else {
            Err(AppError::Forbidden("Admin role required".to_string()))
        }
    }

    pub fn require_manager_or_admin(&self) -> Result<(), AppError> {
        if matches!(self.role, StaffRole::Manager | StaffRole::Admin) {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "Manager or Admin role required".to_string(),
            ))
        }
    }
}

pub fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

fn random_token(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    rand::thread_rng().fill_bytes(&mut buf);
    URL_SAFE_NO_PAD.encode(buf)
}

fn extract_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    let cookie_header = headers.get(header::COOKIE)?.to_str().ok()?;
    for part in cookie_header.split(';') {
        let trimmed = part.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim() == name {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let sid = extract_cookie(&parts.headers, "sid")
            .ok_or_else(|| AppError::Unauthorized("Missing session cookie".to_string()))?;
        let token_hash = hash_token(&sid);

        let row = sqlx::query_as::<_, AuthUser>(
            r#"
            SELECT s.id, s.employee_id, s.email, s.name, s.role, s.expected_daily_minutes
            FROM sessions sess
            JOIN staff s ON s.id = sess.staff_id
            WHERE sess.token_hash = $1
              AND sess.expires_at > NOW()
              AND s.is_active = TRUE
            "#,
        )
        .bind(&token_hash)
        .fetch_optional(&state.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

        row.ok_or_else(|| AppError::Unauthorized("Invalid or expired session".to_string()))
    }
}

pub async fn google_login(State(state): State<AppState>) -> Result<Response, AppError> {
    if state.google_client_id.is_empty() {
        return Err(AppError::Internal(
            "GOOGLE_CLIENT_ID is not configured".to_string(),
        ));
    }

    let oauth_state = random_token(24);
    let nonce = random_token(24);
    let code_verifier = random_token(32);

    let mut challenge_hasher = Sha256::new();
    challenge_hasher.update(code_verifier.as_bytes());
    let code_challenge = URL_SAFE_NO_PAD.encode(challenge_hasher.finalize());

    let tx_payload = format!("{oauth_state}:{nonce}:{code_verifier}");
    let cookie = format!(
        "oauth_tx={tx_payload}; HttpOnly; Secure; SameSite=Lax; Path=/api/auth/google/callback; Max-Age=300"
    );

    let auth_url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope=openid%20email%20profile&hd=alphabet.school&state={}&nonce={}&code_challenge={}&code_challenge_method=S256",
        urlencoding::encode(&state.google_client_id),
        urlencoding::encode(&state.google_redirect_uri),
        urlencoding::encode(&oauth_state),
        urlencoding::encode(&nonce),
        urlencoding::encode(&code_challenge),
    );

    let mut res = Redirect::temporary(&auth_url).into_response();
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        res.headers_mut().insert(header::SET_COOKIE, val);
    }
    Ok(res)
}

#[derive(Deserialize)]
pub struct GoogleCallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

#[derive(Deserialize)]
struct GoogleTokenResponse {
    access_token: String,
}

#[derive(Deserialize)]
struct GoogleUserInfo {
    sub: String,
    email: String,
    email_verified: bool,
}

pub async fn google_callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<GoogleCallbackQuery>,
) -> Result<Response, AppError> {
    if let Some(err) = query.error {
        return Err(AppError::Unauthorized(format!("Google OAuth error: {err}")));
    }

    let code = query
        .code
        .ok_or_else(|| AppError::BadRequest {
            code: "MISSING_CODE",
            message: "Missing authorization code".to_string(),
            field: Some("code".to_string()),
        })?;
    let returned_state = query
        .state
        .ok_or_else(|| AppError::BadRequest {
            code: "MISSING_STATE",
            message: "Missing OAuth state".to_string(),
            field: Some("state".to_string()),
        })?;

    let tx_cookie = extract_cookie(&headers, "oauth_tx")
        .ok_or_else(|| AppError::Unauthorized("Missing OAuth transaction cookie".to_string()))?;
    let parts: Vec<&str> = tx_cookie.split(':').collect();
    if parts.len() != 3 || parts[0] != returned_state {
        return Err(AppError::Unauthorized("Invalid OAuth state".to_string()));
    }
    let code_verifier = parts[2];

    let token_res = state
        .http_client
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", code.as_str()),
            ("client_id", state.google_client_id.as_str()),
            ("client_secret", state.google_client_secret.as_str()),
            ("redirect_uri", state.google_redirect_uri.as_str()),
            ("grant_type", "authorization_code"),
            ("code_verifier", code_verifier),
        ])
        .send()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    if !token_res.status().is_success() {
        return Err(AppError::Unauthorized(
            "Failed to exchange Google authorization code".to_string(),
        ));
    }

    let token_body: GoogleTokenResponse = token_res
        .json()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let userinfo_res = state
        .http_client
        .get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(&token_body.access_token)
        .send()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    if !userinfo_res.status().is_success() {
        return Err(AppError::Unauthorized(
            "Failed to fetch Google userinfo".to_string(),
        ));
    }

    let info: GoogleUserInfo = userinfo_res
        .json()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    if !info.email_verified || !info.email.to_lowercase().ends_with("@alphabet.school") {
        return Err(AppError::Forbidden(
            "Only verified @alphabet.school accounts are allowed".to_string(),
        ));
    }

    #[derive(sqlx::FromRow)]
    struct StaffAuthRow {
        id: Uuid,
        google_sub: Option<String>,
        is_active: bool,
    }

    let email_lower = info.email.to_lowercase();
    let staff = sqlx::query_as::<_, StaffAuthRow>(
        r#"
        SELECT id, google_sub, is_active
        FROM staff
        WHERE LOWER(email) = $1
        "#,
    )
    .bind(&email_lower)
    .fetch_optional(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::Forbidden("Staff account not found".to_string()))?;

    if !staff.is_active {
        return Err(AppError::Forbidden("Staff account is inactive".to_string()));
    }

    match staff.google_sub {
        Some(ref existing_sub) if existing_sub != &info.sub => {
            return Err(AppError::Forbidden(
                "Google account mismatch for this staff record".to_string(),
            ));
        }
        None => {
            sqlx::query("UPDATE staff SET google_sub = $1, updated_at = NOW() WHERE id = $2")
                .bind(&info.sub)
                .bind(staff.id)
                .execute(&state.pool)
                .await
                .map_err(|e| AppError::Internal(e.to_string()))?;
        }
        _ => {}
    }

    let raw_sid = random_token(32);
    let token_hash = hash_token(&raw_sid);
    let expires_at = Utc::now() + ChronoDuration::days(7);

    sqlx::query("INSERT INTO sessions (staff_id, token_hash, expires_at) VALUES ($1, $2, $3)")
        .bind(staff.id)
        .bind(&token_hash)
        .bind(expires_at)
        .execute(&state.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let sid_cookie = format!(
        "sid={raw_sid}; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=604800"
    );
    let clear_tx = "oauth_tx=; HttpOnly; Secure; SameSite=Lax; Path=/api/auth/google/callback; Max-Age=0";

    let frontend_url = std::env::var("FRONTEND_URL")
        .unwrap_or_else(|_| "http://localhost:5174".to_string());
    let mut res = Redirect::temporary(&format!("{}/calendar", frontend_url.trim_end_matches('/'))).into_response();
    if let Ok(val) = HeaderValue::from_str(&sid_cookie) {
        res.headers_mut().append(header::SET_COOKIE, val);
    }
    if let Ok(val) = HeaderValue::from_str(clear_tx) {
        res.headers_mut().append(header::SET_COOKIE, val);
    }
    Ok(res)
}

#[derive(Deserialize)]
pub struct DevLoginQuery {
    pub email: Option<String>,
}

pub async fn dev_login(
    State(state): State<AppState>,
    Query(query): Query<DevLoginQuery>,
) -> Result<Response, AppError> {
    if std::env::var("ENV").as_deref() != Ok("development") {
        return Err(AppError::NotFound("Not found".to_string()));
    }

    let email = query
        .email
        .or_else(|| std::env::var("SEED_ADMIN_EMAIL").ok())
        .unwrap_or_else(|| "dev@alphabet.school".to_string());

    let staff_id = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM staff WHERE LOWER(email) = LOWER($1) AND is_active = TRUE",
    )
    .bind(email.trim())
    .fetch_optional(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::Forbidden("Staff account not found".to_string()))?;

    let raw_sid = random_token(32);
    let token_hash = hash_token(&raw_sid);
    let expires_at = Utc::now() + ChronoDuration::days(7);

    sqlx::query("INSERT INTO sessions (staff_id, token_hash, expires_at) VALUES ($1, $2, $3)")
        .bind(staff_id)
        .bind(&token_hash)
        .bind(expires_at)
        .execute(&state.pool)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let sid_cookie = format!("sid={raw_sid}; HttpOnly; SameSite=Lax; Path=/; Max-Age=604800");
    let frontend_url = std::env::var("FRONTEND_URL")
        .unwrap_or_else(|_| "http://localhost:5174".to_string());
    let mut res = Redirect::temporary(&format!("{}/calendar", frontend_url.trim_end_matches('/'))).into_response();
    if let Ok(val) = HeaderValue::from_str(&sid_cookie) {
        res.headers_mut().append(header::SET_COOKIE, val);
    }
    Ok(res)
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if let Some(sid) = extract_cookie(&headers, "sid") {
        let token_hash = hash_token(&sid);
        sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
            .bind(&token_hash)
            .execute(&state.pool)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
    }

    let mut res = StatusCode::NO_CONTENT.into_response();
    res.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_static("sid=; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=0"),
    );
    Ok(res)
}

#[derive(Serialize)]
pub struct MeResponse {
    pub staff: AuthUser,
}

pub async fn me(user: AuthUser) -> Json<MeResponse> {
    Json(MeResponse { staff: user })
}

pub async fn seed_admin_if_configured(pool: &PgPool) {
    if let Ok(email) = std::env::var("SEED_ADMIN_EMAIL") {
        let email = email.trim().to_lowercase();
        if email.is_empty() {
            return;
        }
        let res = sqlx::query(
            r#"
            INSERT INTO staff (employee_id, email, name, role, is_active)
            VALUES ('ADMIN-001', $1, 'Seed Admin', 'admin', TRUE)
            ON CONFLICT (email) DO NOTHING
            "#,
        )
        .bind(&email)
        .execute(pool)
        .await;
        if let Err(e) = res {
            tracing::error!(error = %e, "failed to seed admin");
        } else {
            tracing::info!(%email, "verified seed admin");
        }
    }
}

pub fn spawn_session_cleanup(pool: PgPool) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(3600));
        loop {
            interval.tick().await;
            if let Err(e) = sqlx::query("DELETE FROM sessions WHERE expires_at <= NOW()")
                .execute(&pool)
                .await
            {
                tracing::error!(error = %e, "failed to purge expired sessions");
            }
        }
    });
}

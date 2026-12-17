use crate::{
    auth::{AuthUser, StaffRole},
    error::AppError,
    state::AppState,
};
use axum::{
    extract::{Multipart, Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Serialize, sqlx::FromRow)]
pub struct StaffMemberDto {
    pub id: Uuid,
    pub employee_id: String,
    pub email: String,
    pub name: String,
    pub role: StaffRole,
    pub manager_id: Option<Uuid>,
    pub expected_daily_minutes: i32,
    pub is_active: bool,
}

#[derive(Deserialize)]
pub struct UpdateStaffReq {
    pub role: Option<StaffRole>,
    pub is_active: Option<bool>,
    pub expected_daily_minutes: Option<i32>,
}

pub async fn list_staff(
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<StaffMemberDto>>, AppError> {
    user.require_admin()?;
    let rows = sqlx::query_as::<_, StaffMemberDto>(
        r#"
        SELECT id, employee_id, email, name, role, manager_id, expected_daily_minutes, is_active
        FROM staff
        ORDER BY name ASC
        LIMIT 500
        "#,
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(rows))
}

pub async fn update_staff(
    user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateStaffReq>,
) -> Result<Json<StaffMemberDto>, AppError> {
    user.require_admin()?;
    if let Some(mins) = req.expected_daily_minutes {
        if !(1..=1440).contains(&mins) {
            return Err(AppError::BadRequest {
                code: "INVALID_MINUTES",
                message: "expected_daily_minutes must be between 1 and 1440".to_string(),
                field: Some("expected_daily_minutes".to_string()),
            });
        }
    }

    let row = sqlx::query_as::<_, StaffMemberDto>(
        r#"
        UPDATE staff
        SET role = COALESCE($1, role),
            is_active = COALESCE($2, is_active),
            expected_daily_minutes = COALESCE($3, expected_daily_minutes),
            updated_at = NOW()
        WHERE id = $4
        RETURNING id, employee_id, email, name, role, manager_id, expected_daily_minutes, is_active
        "#,
    )
    .bind(req.role)
    .bind(req.is_active)
    .bind(req.expected_daily_minutes)
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Staff member not found".to_string()))?;

    Ok(Json(row))
}

#[derive(Serialize, sqlx::FromRow)]
pub struct CategoryDto {
    pub id: Uuid,
    pub name: String,
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Deserialize)]
pub struct CreateCategoryReq {
    pub name: String,
}

#[derive(Deserialize)]
pub struct UpdateCategoryReq {
    pub name: Option<String>,
    pub archived: Option<bool>,
}

pub async fn list_categories(
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<CategoryDto>>, AppError> {
    let _ = user;
    let rows = sqlx::query_as::<_, CategoryDto>(
        "SELECT id, name, archived_at FROM categories ORDER BY name ASC",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(rows))
}

pub async fn create_category(
    user: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<CreateCategoryReq>,
) -> Result<(StatusCode, Json<CategoryDto>), AppError> {
    user.require_admin()?;
    let name = req.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::BadRequest {
            code: "INVALID_NAME",
            message: "Category name cannot be empty".to_string(),
            field: Some("name".to_string()),
        });
    }

    let row = sqlx::query_as::<_, CategoryDto>(
        "INSERT INTO categories (name) VALUES ($1) RETURNING id, name, archived_at",
    )
    .bind(&name)
    .fetch_one(&state.pool)
    .await
    .map_err(|e| AppError::Conflict {
        code: "CATEGORY_EXISTS",
        message: format!("Category already exists or invalid: {e}"),
    })?;

    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn update_category(
    user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateCategoryReq>,
) -> Result<Json<CategoryDto>, AppError> {
    user.require_admin()?;
    let row = sqlx::query_as::<_, CategoryDto>(
        r#"
        UPDATE categories
        SET name = COALESCE($1, name),
            archived_at = CASE
                WHEN $2::bool IS TRUE THEN COALESCE(archived_at, NOW())
                WHEN $2::bool IS FALSE THEN NULL
                ELSE archived_at
            END
        WHERE id = $3
        RETURNING id, name, archived_at
        "#,
    )
    .bind(req.name.as_deref().map(str::trim))
    .bind(req.archived)
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Category not found".to_string()))?;

    Ok(Json(row))
}

#[derive(Debug, Deserialize)]
struct CsvStaffRow {
    employee_id: String,
    email: String,
    name: String,
    role: String,
    manager_employee_id: String,
    expected_daily_minutes: String,
}

#[derive(Serialize)]
pub struct ImportErrorRow {
    pub row: usize,
    pub field: String,
    pub message: String,
}

#[derive(Serialize)]
pub struct ImportPreviewResponse {
    pub valid_count: usize,
    pub errors: Vec<ImportErrorRow>,
    pub payload_hash: String,
}

#[derive(Serialize)]
pub struct ImportCommitResponse {
    pub upserted_count: usize,
}

struct ParsedStaffRow {
    employee_id: String,
    email: String,
    name: String,
    role: StaffRole,
    manager_employee_id: Option<String>,
    expected_daily_minutes: i32,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

fn parse_csv_rows(bytes: &[u8]) -> Result<(Vec<ParsedStaffRow>, Vec<ImportErrorRow>), AppError> {
    let mut rdr = csv::ReaderBuilder::new().trim(csv::Trim::All).from_reader(bytes);
    let mut valid = Vec::new();
    let mut errors = Vec::new();

    for (idx, result) in rdr.deserialize::<CsvStaffRow>().enumerate() {
        let row_num = idx + 2;
        let rec = match result {
            Ok(r) => r,
            Err(e) => {
                errors.push(ImportErrorRow {
                    row: row_num,
                    field: "csv".to_string(),
                    message: e.to_string(),
                });
                continue;
            }
        };

        if rec.employee_id.is_empty() {
            errors.push(ImportErrorRow {
                row: row_num,
                field: "employee_id".to_string(),
                message: "employee_id is required".to_string(),
            });
            continue;
        }
        if !rec.email.to_lowercase().ends_with("@alphabet.school") {
            errors.push(ImportErrorRow {
                row: row_num,
                field: "email".to_string(),
                message: "email must end with @alphabet.school".to_string(),
            });
            continue;
        }
        let role = match rec.role.to_lowercase().as_str() {
            "staff" => StaffRole::Staff,
            "manager" => StaffRole::Manager,
            "admin" => StaffRole::Admin,
            _ => {
                errors.push(ImportErrorRow {
                    row: row_num,
                    field: "role".to_string(),
                    message: "role must be staff, manager, or admin".to_string(),
                });
                continue;
            }
        };
        let expected_daily_minutes: i32 = if rec.expected_daily_minutes.is_empty() {
            480
        } else {
            match rec.expected_daily_minutes.parse::<i32>() {
                Ok(m) if (1..=1440).contains(&m) => m,
                _ => {
                    errors.push(ImportErrorRow {
                        row: row_num,
                        field: "expected_daily_minutes".to_string(),
                        message: "must be between 1 and 1440".to_string(),
                    });
                    continue;
                }
            }
        };

        valid.push(ParsedStaffRow {
            employee_id: rec.employee_id,
            email: rec.email.to_lowercase(),
            name: rec.name,
            role,
            manager_employee_id: if rec.manager_employee_id.is_empty() {
                None
            } else {
                Some(rec.manager_employee_id)
            },
            expected_daily_minutes,
        });
    }

    Ok((valid, errors))
}

pub fn has_cycle(edges: &HashMap<Uuid, Option<Uuid>>) -> bool {
    let mut state: HashMap<Uuid, u8> = HashMap::new(); // 1 = visiting, 2 = visited
    for &node in edges.keys() {
        if state.get(&node).copied().unwrap_or(0) != 0 {
            continue;
        }
        let mut curr = Some(node);
        let mut path = HashSet::new();
        while let Some(u) = curr {
            if path.contains(&u) {
                return true;
            }
            if state.get(&u).copied().unwrap_or(0) == 2 {
                break;
            }
            path.insert(u);
            curr = edges.get(&u).copied().flatten();
        }
        for v in path {
            state.insert(v, 2);
        }
    }
    false
}

async fn read_multipart_csv(mut multipart: Multipart) -> Result<(Vec<u8>, Option<String>), AppError> {
    let mut file_bytes = None;
    let mut payload_hash = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest {
            code: "INVALID_MULTIPART",
            message: e.to_string(),
            field: None,
        })?
    {
        match field.name() {
            Some("file") => {
                let data = field.bytes().await.map_err(|e| AppError::BadRequest {
                    code: "INVALID_FILE",
                    message: e.to_string(),
                    field: Some("file".to_string()),
                })?;
                file_bytes = Some(data.to_vec());
            }
            Some("payload_hash") => {
                let text = field.text().await.map_err(|e| AppError::BadRequest {
                    code: "INVALID_HASH",
                    message: e.to_string(),
                    field: Some("payload_hash".to_string()),
                })?;
                payload_hash = Some(text.trim().to_string());
            }
            _ => {}
        }
    }

    let bytes = file_bytes.ok_or_else(|| AppError::BadRequest {
        code: "MISSING_FILE",
        message: "CSV file field is required".to_string(),
        field: Some("file".to_string()),
    })?;

    Ok((bytes, payload_hash))
}

pub async fn import_preview(
    user: AuthUser,
    multipart: Multipart,
) -> Result<Json<ImportPreviewResponse>, AppError> {
    user.require_admin()?;
    let (bytes, _) = read_multipart_csv(multipart).await?;
    let payload_hash = sha256_hex(&bytes);
    let (valid, errors) = parse_csv_rows(&bytes)?;

    Ok(Json(ImportPreviewResponse {
        valid_count: valid.len(),
        errors,
        payload_hash,
    }))
}

pub async fn import_commit(
    user: AuthUser,
    State(state): State<AppState>,
    multipart: Multipart,
) -> Result<Json<ImportCommitResponse>, AppError> {
    user.require_admin()?;
    let (bytes, provided_hash) = read_multipart_csv(multipart).await?;
    let actual_hash = sha256_hex(&bytes);
    if provided_hash.as_deref() != Some(actual_hash.as_str()) {
        return Err(AppError::BadRequest {
            code: "HASH_MISMATCH",
            message: "CSV payload_hash does not match uploaded file".to_string(),
            field: Some("payload_hash".to_string()),
        });
    }

    let (rows, errors) = parse_csv_rows(&bytes)?;
    if !errors.is_empty() {
        return Err(AppError::UnprocessableEntity {
            code: "CSV_VALIDATION_FAILED",
            message: format!("{} validation errors in CSV", errors.len()),
            field: Some("file".to_string()),
        });
    }

    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    for row in &rows {
        sqlx::query(
            r#"
            INSERT INTO staff (employee_id, email, name, role, expected_daily_minutes)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (employee_id) DO UPDATE
            SET email = EXCLUDED.email,
                name = EXCLUDED.name,
                role = EXCLUDED.role,
                expected_daily_minutes = EXCLUDED.expected_daily_minutes,
                updated_at = NOW()
            "#,
        )
        .bind(&row.employee_id)
        .bind(&row.email)
        .bind(&row.name)
        .bind(row.role)
        .bind(row.expected_daily_minutes)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    }

    for row in &rows {
        if let Some(ref mgr_emp_id) = row.manager_employee_id {
            let mgr_id: Uuid = sqlx::query_scalar(
                "SELECT id FROM staff WHERE employee_id = $1",
            )
            .bind(mgr_emp_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .ok_or_else(|| AppError::BadRequest {
                code: "MANAGER_NOT_FOUND",
                message: format!("Manager employee_id '{mgr_emp_id}' not found"),
                field: Some("manager_employee_id".to_string()),
            })?;

            sqlx::query(
                "UPDATE staff SET manager_id = $1, updated_at = NOW() WHERE employee_id = $2",
            )
            .bind(mgr_id)
            .bind(&row.employee_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        }
    }

    let all_edges: Vec<(Uuid, Option<Uuid>)> = sqlx::query_as("SELECT id, manager_id FROM staff")
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let edge_map: HashMap<Uuid, Option<Uuid>> = all_edges.into_iter().collect();
    if has_cycle(&edge_map) {
        return Err(AppError::BadRequest {
            code: "HIERARCHY_CYCLE",
            message: "Manager hierarchy contains a cycle".to_string(),
            field: Some("manager_employee_id".to_string()),
        });
    }

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(ImportCommitResponse {
        upserted_count: rows.len(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_cycle_in_manager_tree() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let mut edges = HashMap::new();
        edges.insert(a, Some(b));
        edges.insert(b, Some(a));
        assert!(has_cycle(&edges));
    }

    #[test]
    fn allows_acyclic_manager_tree() {
        let ceo = Uuid::new_v4();
        let mgr = Uuid::new_v4();
        let staff = Uuid::new_v4();
        let mut edges = HashMap::new();
        edges.insert(ceo, None);
        edges.insert(mgr, Some(ceo));
        edges.insert(staff, Some(mgr));
        assert!(!has_cycle(&edges));
    }
}

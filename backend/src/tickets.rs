use crate::{
    auth::{AuthUser, StaffRole},
    error::AppError,
    state::AppState,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Serialize, sqlx::FromRow)]
pub struct TicketDto {
    pub id: Uuid,
    pub reporter_id: Uuid,
    pub reporter_name: String,
    pub reporter_email: String,
    pub route: String,
    pub description: String,
    pub actions_json: Value,
    pub network_json: Value,
    pub console_json: Value,
    pub screenshots: Value,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateTicketReq {
    pub route: String,
    pub description: String,
    pub actions_json: Option<Value>,
    pub network_json: Option<Value>,
    pub console_json: Option<Value>,
    pub screenshots: Option<Vec<String>>,
}

#[derive(Deserialize)]
pub struct UpdateTicketReq {
    pub status: String,
}

pub async fn create_ticket(
    user: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<CreateTicketReq>,
) -> Result<(StatusCode, Json<TicketDto>), AppError> {
    let description = req.description.trim().to_string();
    if description.is_empty() {
        return Err(AppError::BadRequest {
            code: "EMPTY_DESCRIPTION",
            message: "Ticket description is required".to_string(),
            field: Some("description".to_string()),
        });
    }
    let screenshots = req.screenshots.unwrap_or_default();
    if screenshots.len() > 8 {
        return Err(AppError::BadRequest {
            code: "TOO_MANY_SCREENSHOTS",
            message: "Maximum 8 screenshots allowed".to_string(),
            field: Some("screenshots".to_string()),
        });
    }

    let row = sqlx::query_as::<_, TicketDto>(
        r#"
        WITH inserted AS (
            INSERT INTO support_tickets (reporter_id, route, description, actions_json, network_json, console_json, screenshots)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
        )
        SELECT t.id, t.reporter_id, s.name AS reporter_name, s.email AS reporter_email,
               t.route, t.description, t.actions_json, t.network_json, t.console_json, t.screenshots, t.status, t.created_at
        FROM inserted t
        JOIN staff s ON s.id = t.reporter_id
        "#,
    )
    .bind(user.id)
    .bind(&req.route)
    .bind(&description)
    .bind(req.actions_json.unwrap_or_else(|| serde_json::json!([])))
    .bind(req.network_json.unwrap_or_else(|| serde_json::json!([])))
    .bind(req.console_json.unwrap_or_else(|| serde_json::json!([])))
    .bind(serde_json::to_value(screenshots).unwrap_or_else(|_| serde_json::json!([])))
    .fetch_one(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn list_tickets(
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<TicketDto>>, AppError> {
    let rows = if user.role == StaffRole::Admin {
        sqlx::query_as::<_, TicketDto>(
            r#"
            SELECT t.id, t.reporter_id, s.name AS reporter_name, s.email AS reporter_email,
                   t.route, t.description, t.actions_json, t.network_json, t.console_json, t.screenshots, t.status, t.created_at
            FROM support_tickets t
            JOIN staff s ON s.id = t.reporter_id
            ORDER BY t.created_at DESC
            LIMIT 100
            "#,
        )
        .fetch_all(&state.pool)
        .await
    } else {
        sqlx::query_as::<_, TicketDto>(
            r#"
            SELECT t.id, t.reporter_id, s.name AS reporter_name, s.email AS reporter_email,
                   t.route, t.description, t.actions_json, t.network_json, t.console_json, t.screenshots, t.status, t.created_at
            FROM support_tickets t
            JOIN staff s ON s.id = t.reporter_id
            WHERE t.reporter_id = $1
            ORDER BY t.created_at DESC
            LIMIT 100
            "#,
        )
        .bind(user.id)
        .fetch_all(&state.pool)
        .await
    }
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(rows))
}

pub async fn update_ticket_status(
    user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTicketReq>,
) -> Result<Json<TicketDto>, AppError> {
    user.require_admin()?;
    let status = req.status.trim().to_lowercase();
    if !matches!(status.as_str(), "open" | "in_progress" | "resolved") {
        return Err(AppError::BadRequest {
            code: "INVALID_STATUS",
            message: "Status must be open, in_progress, or resolved".to_string(),
            field: Some("status".to_string()),
        });
    }

    let row = sqlx::query_as::<_, TicketDto>(
        r#"
        WITH updated AS (
            UPDATE support_tickets
            SET status = $1
            WHERE id = $2
            RETURNING *
        )
        SELECT t.id, t.reporter_id, s.name AS reporter_name, s.email AS reporter_email,
               t.route, t.description, t.actions_json, t.network_json, t.console_json, t.screenshots, t.status, t.created_at
        FROM updated t
        JOIN staff s ON s.id = t.reporter_id
        "#,
    )
    .bind(&status)
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Ticket not found".to_string()))?;

    Ok(Json(row))
}

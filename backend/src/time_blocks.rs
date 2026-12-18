use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use chrono_tz::Asia::Kolkata;
use serde::{Deserialize, Serialize};
use sqlx::Type;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[sqlx(type_name = "audit_action", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum AuditAction {
    Create,
    Update,
    Delete,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct TimeBlockDto {
    pub id: Uuid,
    pub work_date: NaiveDate,
    pub start_at: DateTime<Utc>,
    pub end_at: DateTime<Utc>,
    pub activity: String,
    pub project_id: Uuid,
    pub task_id: Option<Uuid>,
    pub tags: Vec<String>,
    pub edited_after_cutoff: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct DateRangeQuery {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Deserialize)]
pub struct CreateTimeBlockReq {
    pub start_at: DateTime<Utc>,
    pub end_at: DateTime<Utc>,
    pub activity: String,
    pub project_id: Uuid,
    pub task_id: Option<Uuid>,
    pub tags: Option<Vec<String>>,
}

#[derive(Deserialize)]
pub struct UpdateTimeBlockReq {
    pub start_at: Option<DateTime<Utc>>,
    pub end_at: Option<DateTime<Utc>>,
    pub activity: Option<String>,
    pub project_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub tags: Option<Vec<String>>,
}

pub fn validate_date_range(from: NaiveDate, to: NaiveDate) -> Result<(), AppError> {
    if to < from {
        return Err(AppError::BadRequest {
            code: "INVALID_RANGE",
            message: "`to` must be on or after `from`".to_string(),
            field: Some("to".to_string()),
        });
    }
    if (to - from).num_days() > 90 {
        return Err(AppError::BadRequest {
            code: "RANGE_TOO_LARGE",
            message: "Date range cannot exceed 90 days".to_string(),
            field: Some("to".to_string()),
        });
    }
    Ok(())
}

pub fn ist_work_date(ts: DateTime<Utc>) -> NaiveDate {
    ts.with_timezone(&Kolkata).date_naive()
}

pub fn is_past_ist_cutoff(work_date: NaiveDate, now: DateTime<Utc>) -> bool {
    let today_ist = now.with_timezone(&Kolkata).date_naive();
    work_date < today_ist
}

fn validate_block_times(start_at: DateTime<Utc>, end_at: DateTime<Utc>) -> Result<(), AppError> {
    if end_at <= start_at {
        return Err(AppError::BadRequest {
            code: "INVALID_TIME_RANGE",
            message: "end_at must be after start_at".to_string(),
            field: Some("end_at".to_string()),
        });
    }
    if end_at - start_at > Duration::hours(24) {
        return Err(AppError::BadRequest {
            code: "BLOCK_TOO_LONG",
            message: "Time block cannot exceed 24 hours".to_string(),
            field: Some("end_at".to_string()),
        });
    }
    Ok(())
}

fn map_db_block_err(e: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = e {
        if db_err.constraint() == Some("excl_time_blocks_no_overlap") {
            return AppError::Conflict {
                code: "OVERLAPPING_TIME_BLOCK",
                message: "Time block overlaps with an existing block".to_string(),
            };
        }
    }
    AppError::Internal(e.to_string())
}

pub async fn list_time_blocks(
    user: AuthUser,
    State(state): State<AppState>,
    Query(q): Query<DateRangeQuery>,
) -> Result<Json<Vec<TimeBlockDto>>, AppError> {
    validate_date_range(q.from, q.to)?;
    let rows = sqlx::query_as::<_, TimeBlockDto>(
        r#"
        SELECT id, work_date, start_at, end_at, activity, project_id, task_id, tags, edited_after_cutoff, created_at, updated_at
        FROM time_blocks
        WHERE staff_id = $1 AND work_date BETWEEN $2 AND $3
        ORDER BY start_at ASC
        "#,
    )
    .bind(user.id)
    .bind(q.from)
    .bind(q.to)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(rows))
}

pub async fn create_time_block(
    user: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<CreateTimeBlockReq>,
) -> Result<(StatusCode, Json<TimeBlockDto>), AppError> {
    validate_block_times(req.start_at, req.end_at)?;
    let activity = req.activity.trim().to_string();
    if activity.is_empty() {
        return Err(AppError::BadRequest {
            code: "INVALID_ACTIVITY",
            message: "activity cannot be empty".to_string(),
            field: Some("activity".to_string()),
        });
    }

    let now = Utc::now();
    let work_date = ist_work_date(req.start_at);
    let past_cutoff = is_past_ist_cutoff(work_date, now);
    let cutoff_decision = if past_cutoff {
        "past_cutoff_create"
    } else {
        "same_day_create"
    };

    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let manager_id: Option<Uuid> = sqlx::query_scalar("SELECT manager_id FROM staff WHERE id = $1")
        .bind(user.id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let block = sqlx::query_as::<_, TimeBlockDto>(
        r#"
        INSERT INTO time_blocks (staff_id, work_date, start_at, end_at, activity, project_id, task_id, tags, edited_after_cutoff, snapshot_manager_id)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING id, work_date, start_at, end_at, activity, project_id, task_id, tags, edited_after_cutoff, created_at, updated_at
        "#,
    )
    .bind(user.id)
    .bind(work_date)
    .bind(req.start_at)
    .bind(req.end_at)
    .bind(&activity)
    .bind(req.project_id)
    .bind(req.task_id)
    .bind(req.tags.unwrap_or_default())
    .bind(past_cutoff)
    .bind(manager_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_db_block_err)?;

    let new_payload = serde_json::to_value(&block).unwrap_or_default();
    sqlx::query(
        r#"
        INSERT INTO time_block_audit_logs (time_block_id, actor_id, action, new_payload, cutoff_decision)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(block.id)
    .bind(user.id)
    .bind(AuditAction::Create)
    .bind(new_payload)
    .bind(cutoff_decision)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok((StatusCode::CREATED, Json(block)))
}

pub async fn update_time_block(
    user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTimeBlockReq>,
) -> Result<Json<TimeBlockDto>, AppError> {
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let existing = sqlx::query_as::<_, TimeBlockDto>(
        r#"
        SELECT id, work_date, start_at, end_at, activity, project_id, task_id, tags, edited_after_cutoff, created_at, updated_at
        FROM time_blocks
        WHERE id = $1 AND staff_id = $2
        "#,
    )
    .bind(id)
    .bind(user.id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Time block not found".to_string()))?;

    let start_at = req.start_at.unwrap_or(existing.start_at);
    let end_at = req.end_at.unwrap_or(existing.end_at);
    validate_block_times(start_at, end_at)?;

    let activity = req
        .activity
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| existing.activity.clone());
    let project_id = req.project_id.unwrap_or(existing.project_id);
    let task_id = req.task_id.or(existing.task_id);
    let tags = req.tags.unwrap_or(existing.tags.clone());

    let now = Utc::now();
    let work_date = ist_work_date(start_at);
    let past_cutoff = existing.edited_after_cutoff || is_past_ist_cutoff(work_date, now);
    let cutoff_decision = if is_past_ist_cutoff(work_date, now) {
        "past_cutoff_update"
    } else {
        "same_day_update"
    };

    let updated = sqlx::query_as::<_, TimeBlockDto>(
        r#"
        UPDATE time_blocks
        SET work_date = $1, start_at = $2, end_at = $3, activity = $4, project_id = $5, task_id = $6, tags = $7,
            edited_after_cutoff = $8, updated_at = NOW()
        WHERE id = $9 AND staff_id = $10
        RETURNING id, work_date, start_at, end_at, activity, project_id, task_id, tags, edited_after_cutoff, created_at, updated_at
        "#,
    )
    .bind(work_date)
    .bind(start_at)
    .bind(end_at)
    .bind(&activity)
    .bind(project_id)
    .bind(task_id)
    .bind(tags)
    .bind(past_cutoff)
    .bind(id)
    .bind(user.id)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_db_block_err)?;

    let old_payload = serde_json::to_value(&existing).unwrap_or_default();
    let new_payload = serde_json::to_value(&updated).unwrap_or_default();
    sqlx::query(
        r#"
        INSERT INTO time_block_audit_logs (time_block_id, actor_id, action, old_payload, new_payload, cutoff_decision)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(AuditAction::Update)
    .bind(old_payload)
    .bind(new_payload)
    .bind(cutoff_decision)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(updated))
}

pub async fn delete_time_block(
    user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let existing = sqlx::query_as::<_, TimeBlockDto>(
        r#"
        SELECT id, work_date, start_at, end_at, activity, project_id, task_id, tags, edited_after_cutoff, created_at, updated_at
        FROM time_blocks
        WHERE id = $1 AND staff_id = $2
        "#,
    )
    .bind(id)
    .bind(user.id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?
    .ok_or_else(|| AppError::NotFound("Time block not found".to_string()))?;

    sqlx::query("DELETE FROM time_blocks WHERE id = $1 AND staff_id = $2")
        .bind(id)
        .bind(user.id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let cutoff_decision = if is_past_ist_cutoff(existing.work_date, Utc::now()) {
        "past_cutoff_delete"
    } else {
        "same_day_delete"
    };
    let old_payload = serde_json::to_value(&existing).unwrap_or_default();
    sqlx::query(
        r#"
        INSERT INTO time_block_audit_logs (time_block_id, actor_id, action, old_payload, cutoff_decision)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(id)
    .bind(user.id)
    .bind(AuditAction::Delete)
    .bind(old_payload)
    .bind(cutoff_decision)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn ist_midnight_boundary_assigns_correct_work_date() {
        // 2026-12-17 18:29:59 UTC == 2026-12-17 23:59:59 IST
        let before_midnight = Utc.with_ymd_and_hms(2026, 12, 17, 18, 29, 59).unwrap();
        assert_eq!(
            ist_work_date(before_midnight),
            NaiveDate::from_ymd_opt(2026, 12, 17).unwrap()
        );

        // 2026-12-17 18:30:01 UTC == 2026-12-18 00:00:01 IST
        let after_midnight = Utc.with_ymd_and_hms(2026, 12, 17, 18, 30, 1).unwrap();
        assert_eq!(
            ist_work_date(after_midnight),
            NaiveDate::from_ymd_opt(2026, 12, 18).unwrap()
        );
        assert!(is_past_ist_cutoff(
            NaiveDate::from_ymd_opt(2026, 12, 17).unwrap(),
            after_midnight
        ));
    }

    #[test]
    fn rejects_date_range_over_90_days() {
        let from = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let to = NaiveDate::from_ymd_opt(2026, 4, 2).unwrap();
        assert!(validate_date_range(from, to).is_err());
    }
}

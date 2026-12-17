use crate::{
    auth::AuthUser,
    error::AppError,
    state::AppState,
    time_blocks::validate_date_range,
};
use axum::{
    body::Body,
    extract::{Query, State},
    http::{header, HeaderValue, Response},
    Json,
};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct TeamLogsQuery {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct TeamLogDto {
    pub id: Uuid,
    pub staff_id: Uuid,
    pub staff_name: String,
    pub work_date: NaiveDate,
    pub start_at: DateTime<Utc>,
    pub end_at: DateTime<Utc>,
    pub activity: String,
    pub category_name: String,
    pub edited_after_cutoff: bool,
}

pub async fn team_logs(
    user: AuthUser,
    State(state): State<AppState>,
    Query(q): Query<TeamLogsQuery>,
) -> Result<Json<Vec<TeamLogDto>>, AppError> {
    user.require_manager_or_admin()?;
    validate_date_range(q.from, q.to)?;
    let limit = q.limit.unwrap_or(100).clamp(1, 500);
    let offset = q.offset.unwrap_or(0).max(0);

    let rows = sqlx::query_as::<_, TeamLogDto>(
        r#"
        WITH RECURSIVE subordinates AS (
            SELECT id FROM staff WHERE manager_id = $1
            UNION
            SELECT s.id FROM staff s INNER JOIN subordinates sub ON s.manager_id = sub.id
        )
        SELECT tb.id, tb.staff_id, s.name AS staff_name, tb.work_date, tb.start_at, tb.end_at,
               tb.activity, c.name AS category_name, tb.edited_after_cutoff
        FROM time_blocks tb
        JOIN staff s ON s.id = tb.staff_id
        JOIN categories c ON c.id = tb.category_id
        WHERE (tb.staff_id IN (SELECT id FROM subordinates) OR tb.snapshot_manager_id = $1)
          AND tb.work_date BETWEEN $2 AND $3
        ORDER BY tb.work_date DESC, tb.start_at ASC
        LIMIT $4 OFFSET $5
        "#,
    )
    .bind(user.id)
    .bind(q.from)
    .bind(q.to)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(rows))
}

#[derive(Deserialize)]
pub struct AdminRangeQuery {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct CategoryBreakdownDto {
    pub category_name: String,
    pub logged_minutes: i64,
}

#[derive(Serialize)]
pub struct ProductivityResponse {
    pub active_staff_count: i64,
    pub logged_minutes: i64,
    pub expected_minutes: i64,
    pub post_cutoff_edits: i64,
    pub categories: Vec<CategoryBreakdownDto>,
}

pub async fn admin_productivity(
    user: AuthUser,
    State(state): State<AppState>,
    Query(q): Query<AdminRangeQuery>,
) -> Result<Json<ProductivityResponse>, AppError> {
    user.require_admin()?;
    validate_date_range(q.from, q.to)?;
    let days = (q.to - q.from).num_days() + 1;

    let (active_staff_count, daily_expected): (i64, i64) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint, COALESCE(SUM(expected_daily_minutes), 0)::bigint
        FROM staff
        WHERE is_active = TRUE
        "#,
    )
    .fetch_one(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let (logged_minutes, post_cutoff_edits): (i64, i64) = sqlx::query_as(
        r#"
        SELECT COALESCE(SUM(EXTRACT(EPOCH FROM (end_at - start_at)) / 60), 0)::bigint,
               COUNT(*) FILTER (WHERE edited_after_cutoff = TRUE)::bigint
        FROM time_blocks
        WHERE work_date BETWEEN $1 AND $2
        "#,
    )
    .bind(q.from)
    .bind(q.to)
    .fetch_one(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let categories = sqlx::query_as::<_, CategoryBreakdownDto>(
        r#"
        SELECT c.name AS category_name,
               COALESCE(SUM(EXTRACT(EPOCH FROM (tb.end_at - tb.start_at)) / 60), 0)::bigint AS logged_minutes
        FROM time_blocks tb
        JOIN categories c ON c.id = tb.category_id
        WHERE tb.work_date BETWEEN $1 AND $2
        GROUP BY c.name
        ORDER BY logged_minutes DESC
        "#,
    )
    .bind(q.from)
    .bind(q.to)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(ProductivityResponse {
        active_staff_count,
        logged_minutes,
        expected_minutes: daily_expected * days,
        post_cutoff_edits,
        categories,
    }))
}

pub fn escape_csv_cell(val: &str) -> String {
    let needs_prefix = val.starts_with('=')
        || val.starts_with('+')
        || val.starts_with('-')
        || val.starts_with('@');
    let safe = if needs_prefix {
        format!("'{val}")
    } else {
        val.to_string()
    };
    if safe.contains(',') || safe.contains('"') || safe.contains('\n') {
        format!("\"{}\"", safe.replace('"', "\"\""))
    } else {
        safe
    }
}

pub async fn admin_export_csv(
    user: AuthUser,
    State(state): State<AppState>,
    Query(q): Query<AdminRangeQuery>,
) -> Result<Response<Body>, AppError> {
    user.require_admin()?;
    validate_date_range(q.from, q.to)?;

    #[derive(sqlx::FromRow)]
    struct ExportRow {
        employee_id: String,
        staff_name: String,
        work_date: NaiveDate,
        start_at: DateTime<Utc>,
        end_at: DateTime<Utc>,
        category_name: String,
        activity: String,
        edited_after_cutoff: bool,
    }

    let rows = sqlx::query_as::<_, ExportRow>(
        r#"
        SELECT s.employee_id, s.name AS staff_name, tb.work_date, tb.start_at, tb.end_at,
               c.name AS category_name, tb.activity, tb.edited_after_cutoff
        FROM time_blocks tb
        JOIN staff s ON s.id = tb.staff_id
        JOIN categories c ON c.id = tb.category_id
        WHERE tb.work_date BETWEEN $1 AND $2
        ORDER BY tb.work_date ASC, s.employee_id ASC, tb.start_at ASC
        "#,
    )
    .bind(q.from)
    .bind(q.to)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut out = String::from(
        "employee_id,staff_name,work_date,start_at,end_at,category,activity,edited_after_cutoff\n",
    );
    for r in rows {
        let line = format!(
            "{},{},{},{},{},{},{},{}\n",
            escape_csv_cell(&r.employee_id),
            escape_csv_cell(&r.staff_name),
            r.work_date,
            r.start_at.to_rfc3339(),
            r.end_at.to_rfc3339(),
            escape_csv_cell(&r.category_name),
            escape_csv_cell(&r.activity),
            r.edited_after_cutoff
        );
        out.push_str(&line);
    }

    let mut res = Response::new(Body::from(out));
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    res.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"alphabet-tracker-export.csv\""),
    );
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_csv_formula_injection() {
        assert_eq!(escape_csv_cell("=CMD()"), "'=CMD()");
        assert_eq!(escape_csv_cell("+1+1"), "'+1+1");
        assert_eq!(escape_csv_cell("-2+3"), "'-2+3");
        assert_eq!(escape_csv_cell("@SUM(A1)"), "'@SUM(A1)");
        assert_eq!(escape_csv_cell("Teaching, Grade 5"), "\"Teaching, Grade 5\"");
    }
}

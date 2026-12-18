use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    auth::AuthenticatedStaff,
    error::AppError,
    state::AppState,
};

// --- PROJECTS ---

#[derive(Serialize, FromRow)]
pub struct ProjectDto {
    pub id: Uuid,
    pub name: String,
    pub color: String,
    pub archived_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub color: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateProjectRequest {
    pub name: Option<String>,
    pub color: Option<String>,
    pub archived: Option<bool>,
}

pub async fn list_projects(
    State(state): State<AppState>,
    _user: AuthenticatedStaff,
) -> Result<Json<Vec<ProjectDto>>, AppError> {
    let rows = sqlx::query_as::<_, ProjectDto>(
        "SELECT id, name, color, archived_at, created_at FROM projects ORDER BY name ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows))
}

pub async fn create_project(
    State(state): State<AppState>,
    _user: AuthenticatedStaff,
    Json(req): Json<CreateProjectRequest>,
) -> Result<(StatusCode, Json<ProjectDto>), AppError> {
    let name = req.name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest {
            code: "INVALID_INPUT",
            message: "Project name is required".into(),
            field: Some("name".into()),
        });
    }
    let color = req.color.unwrap_or_else(|| "#b8338a".to_string());
    let row = sqlx::query_as::<_, ProjectDto>(
        "INSERT INTO projects (name, color) VALUES ($1, $2) RETURNING id, name, color, archived_at, created_at",
    )
    .bind(name)
    .bind(color)
    .fetch_one(&state.pool)
    .await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn update_project(
    State(state): State<AppState>,
    _user: AuthenticatedStaff,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateProjectRequest>,
) -> Result<Json<ProjectDto>, AppError> {
    let existing = sqlx::query_as::<_, ProjectDto>(
        "SELECT id, name, color, archived_at, created_at FROM projects WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Project not found".into()))?;

    let name = req.name.unwrap_or(existing.name);
    let color = req.color.unwrap_or(existing.color);
    let archived_at = match req.archived {
        Some(true) => Some(Utc::now()),
        Some(false) => None,
        None => existing.archived_at,
    };

    let updated = sqlx::query_as::<_, ProjectDto>(
        "UPDATE projects SET name = $1, color = $2, archived_at = $3 WHERE id = $4 RETURNING id, name, color, archived_at, created_at",
    )
    .bind(name.trim())
    .bind(color)
    .bind(archived_at)
    .bind(id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(updated))
}

// --- TASKS ---

#[derive(Serialize, FromRow)]
pub struct TaskDto {
    pub id: Uuid,
    pub project_id: Uuid,
    pub title: String,
    pub assignee_id: Option<Uuid>,
    pub status: String,
    pub priority: String,
    pub due_date: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateTaskRequest {
    pub project_id: Uuid,
    pub title: String,
    pub assignee_id: Option<Uuid>,
    pub status: Option<String>,
    pub priority: Option<String>,
    pub due_date: Option<NaiveDate>,
}

#[derive(Deserialize)]
pub struct UpdateTaskRequest {
    pub project_id: Option<Uuid>,
    pub title: Option<String>,
    pub assignee_id: Option<Uuid>,
    pub status: Option<String>,
    pub priority: Option<String>,
    pub due_date: Option<NaiveDate>,
}

pub async fn list_tasks(
    State(state): State<AppState>,
    _user: AuthenticatedStaff,
) -> Result<Json<Vec<TaskDto>>, AppError> {
    let rows = sqlx::query_as::<_, TaskDto>(
        "SELECT id, project_id, title, assignee_id, status, priority, due_date, created_at, updated_at FROM tasks ORDER BY created_at DESC",
    )
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows))
}

pub async fn create_task(
    State(state): State<AppState>,
    _user: AuthenticatedStaff,
    Json(req): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<TaskDto>), AppError> {
    let title = req.title.trim();
    if title.is_empty() {
        return Err(AppError::BadRequest {
            code: "INVALID_INPUT",
            message: "Task title is required".into(),
            field: Some("title".into()),
        });
    }
    let status = req.status.unwrap_or_else(|| "todo".to_string());
    let priority = req.priority.unwrap_or_else(|| "medium".to_string());

    let row = sqlx::query_as::<_, TaskDto>(
        "INSERT INTO tasks (project_id, title, assignee_id, status, priority, due_date) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id, project_id, title, assignee_id, status, priority, due_date, created_at, updated_at",
    )
    .bind(req.project_id)
    .bind(title)
    .bind(req.assignee_id)
    .bind(status)
    .bind(priority)
    .bind(req.due_date)
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn update_task(
    State(state): State<AppState>,
    _user: AuthenticatedStaff,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTaskRequest>,
) -> Result<Json<TaskDto>, AppError> {
    let existing = sqlx::query_as::<_, TaskDto>(
        "SELECT id, project_id, title, assignee_id, status, priority, due_date, created_at, updated_at FROM tasks WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Task not found".into()))?;

    let project_id = req.project_id.unwrap_or(existing.project_id);
    let title = req.title.unwrap_or(existing.title);
    let assignee_id = req.assignee_id.or(existing.assignee_id);
    let status = req.status.unwrap_or(existing.status);
    let priority = req.priority.unwrap_or(existing.priority);
    let due_date = req.due_date.or(existing.due_date);

    let updated = sqlx::query_as::<_, TaskDto>(
        "UPDATE tasks SET project_id = $1, title = $2, assignee_id = $3, status = $4, priority = $5, due_date = $6, updated_at = NOW() WHERE id = $7 RETURNING id, project_id, title, assignee_id, status, priority, due_date, created_at, updated_at",
    )
    .bind(project_id)
    .bind(title.trim())
    .bind(assignee_id)
    .bind(status)
    .bind(priority)
    .bind(due_date)
    .bind(id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(updated))
}

pub async fn delete_task(
    State(state): State<AppState>,
    _user: AuthenticatedStaff,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let res = sqlx::query("DELETE FROM tasks WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Task not found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

// --- SAVED VIEWS ---

#[derive(Serialize, FromRow)]
pub struct SavedViewDto {
    pub id: Uuid,
    pub scope: String,
    pub name: String,
    pub query_state: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct SavedViewQuery {
    pub scope: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateSavedViewRequest {
    pub scope: String,
    pub name: String,
    pub query_state: Value,
}

pub async fn list_saved_views(
    State(state): State<AppState>,
    user: AuthenticatedStaff,
    Query(q): Query<SavedViewQuery>,
) -> Result<Json<Vec<SavedViewDto>>, AppError> {
    let rows = if let Some(scope) = q.scope {
        sqlx::query_as::<_, SavedViewDto>(
            "SELECT id, scope, name, query_state, created_at FROM saved_views WHERE staff_id = $1 AND scope = $2 ORDER BY created_at DESC",
        )
        .bind(user.id)
        .bind(scope)
        .fetch_all(&state.pool)
        .await?
    } else {
        sqlx::query_as::<_, SavedViewDto>(
            "SELECT id, scope, name, query_state, created_at FROM saved_views WHERE staff_id = $1 ORDER BY created_at DESC",
        )
        .bind(user.id)
        .fetch_all(&state.pool)
        .await?
    };
    Ok(Json(rows))
}

pub async fn create_saved_view(
    State(state): State<AppState>,
    user: AuthenticatedStaff,
    Json(req): Json<CreateSavedViewRequest>,
) -> Result<(StatusCode, Json<SavedViewDto>), AppError> {
    let name = req.name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest {
            code: "INVALID_INPUT",
            message: "View name is required".into(),
            field: Some("name".into()),
        });
    }
    let row = sqlx::query_as::<_, SavedViewDto>(
        "INSERT INTO saved_views (staff_id, scope, name, query_state) VALUES ($1, $2, $3, $4) RETURNING id, scope, name, query_state, created_at",
    )
    .bind(user.id)
    .bind(req.scope)
    .bind(name)
    .bind(req.query_state)
    .fetch_one(&state.pool)
    .await?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn delete_saved_view(
    State(state): State<AppState>,
    user: AuthenticatedStaff,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let res = sqlx::query("DELETE FROM saved_views WHERE id = $1 AND staff_id = $2")
        .bind(id)
        .bind(user.id)
        .execute(&state.pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Saved view not found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

// --- TIMESHEET ---

#[derive(Deserialize)]
pub struct TimesheetQuery {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Serialize, FromRow)]
pub struct TimesheetCellDto {
    pub project_id: Uuid,
    pub project_name: String,
    pub project_color: String,
    pub work_date: NaiveDate,
    pub total_minutes: i64,
}

pub async fn get_timesheet(
    State(state): State<AppState>,
    user: AuthenticatedStaff,
    Query(q): Query<TimesheetQuery>,
) -> Result<Json<Vec<TimesheetCellDto>>, AppError> {
    let rows = sqlx::query_as::<_, TimesheetCellDto>(
        r#"
        SELECT p.id AS project_id, p.name AS project_name, p.color AS project_color,
               tb.work_date,
               COALESCE(SUM(EXTRACT(EPOCH FROM (tb.end_at - tb.start_at)) / 60)::BIGINT, 0) AS total_minutes
        FROM time_blocks tb
        JOIN projects p ON p.id = tb.project_id
        WHERE tb.staff_id = $1 AND tb.work_date >= $2 AND tb.work_date <= $3
        GROUP BY p.id, p.name, p.color, tb.work_date
        ORDER BY p.name ASC, tb.work_date ASC
        "#,
    )
    .bind(user.id)
    .bind(q.from)
    .bind(q.to)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(rows))
}

#[derive(Deserialize)]
pub struct CopyLastWeekRequest {
    pub target_week_start: NaiveDate,
}

#[derive(Serialize)]
pub struct CopyLastWeekResponse {
    pub copied_count: usize,
}

pub async fn copy_last_week(
    State(state): State<AppState>,
    user: AuthenticatedStaff,
    Json(req): Json<CopyLastWeekRequest>,
) -> Result<Json<CopyLastWeekResponse>, AppError> {
    let prev_start = req.target_week_start - Duration::days(7);
    let prev_end = req.target_week_start - Duration::days(1);

    #[derive(FromRow)]
    struct PrevBlock {
        work_date: NaiveDate,
        start_at: DateTime<Utc>,
        end_at: DateTime<Utc>,
        activity: String,
        project_id: Uuid,
        task_id: Option<Uuid>,
        tags: Vec<String>,
    }

    let prev_blocks = sqlx::query_as::<_, PrevBlock>(
        "SELECT work_date, start_at, end_at, activity, project_id, task_id, tags FROM time_blocks WHERE staff_id = $1 AND work_date >= $2 AND work_date <= $3",
    )
    .bind(user.id)
    .bind(prev_start)
    .bind(prev_end)
    .fetch_all(&state.pool)
    .await?;

    let mut copied = 0usize;
    for b in prev_blocks {
        let new_date = b.work_date + Duration::days(7);
        let new_start = b.start_at + Duration::days(7);
        let new_end = b.end_at + Duration::days(7);

        let res = sqlx::query(
            r#"
            INSERT INTO time_blocks (staff_id, work_date, start_at, end_at, activity, project_id, task_id, tags, edited_after_cutoff)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, FALSE)
            ON CONFLICT DO NOTHING
            "#,
        )
        .bind(user.id)
        .bind(new_date)
        .bind(new_start)
        .bind(new_end)
        .bind(&b.activity)
        .bind(b.project_id)
        .bind(b.task_id)
        .bind(&b.tags)
        .execute(&state.pool)
        .await;

        if let Ok(r) = res {
            if r.rows_affected() > 0 {
                copied += 1;
            }
        }
    }

    Ok(Json(CopyLastWeekResponse { copied_count: copied }))
}

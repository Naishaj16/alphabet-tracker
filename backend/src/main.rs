mod admin_import;
mod ai_insights;
mod auth;
mod dashboards;
mod error;
mod projects_tasks;
mod state;
mod tickets;
mod time_blocks;

use axum::{
    extract::{DefaultBodyLimit, Request},
    http::{header, HeaderValue},
    middleware::{self, Next},
    response::Response,
    routing::{get, patch, post},
    Json, Router,
};
use serde::Serialize;
use sqlx::postgres::PgPoolOptions;
use state::AppState;
use std::{net::SocketAddr, time::Duration};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

const MAX_BODY_BYTES: usize = 5 * 1024 * 1024;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "alphabet-tracker-backend",
    })
}

async fn security_headers_and_request_id(mut req: Request, next: Next) -> Response {
    let request_id = Uuid::new_v4().to_string();
    req.headers_mut().insert(
        "x-request-id",
        HeaderValue::from_str(&request_id).unwrap_or_else(|_| HeaderValue::from_static("unknown")),
    );

    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers.insert(
        header::HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::HeaderName::from_static("x-frame-options"),
        HeaderValue::from_static("DENY"),
    );
    if let Ok(val) = HeaderValue::from_str(&request_id) {
        headers.insert(header::HeaderName::from_static("x-request-id"), val);
    }
    res
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutdown signal received");
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://alphabet:alphabet_secret@localhost:5432/alphabet_tracker".to_string());

    let pool = PgPoolOptions::new()
        .max_connections(20)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&database_url)
        .await
        .expect("failed to connect to PostgreSQL");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("failed to run database migrations");
    tracing::info!("database migrations applied");

    auth::seed_admin_if_configured(&pool).await;
    auth::spawn_session_cleanup(pool.clone());

    let app_state = AppState {
        pool,
        google_client_id: std::env::var("GOOGLE_CLIENT_ID").unwrap_or_default(),
        google_client_secret: std::env::var("GOOGLE_CLIENT_SECRET").unwrap_or_default(),
        google_redirect_uri: std::env::var("GOOGLE_REDIRECT_URI")
            .unwrap_or_else(|_| "http://localhost:8080/api/auth/google/callback".to_string()),
        http_client: reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("http client"),
    };

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/auth/google", get(auth::google_login))
        .route("/api/auth/google/callback", get(auth::google_callback))
        .route("/api/auth/dev-login", get(auth::dev_login))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/auth/me", get(auth::me))
        .route(
            "/api/admin/staff",
            get(admin_import::list_staff),
        )
        .route(
            "/api/admin/staff/{id}",
            patch(admin_import::update_staff),
        )
        .route(
            "/api/projects",
            get(projects_tasks::list_projects).post(projects_tasks::create_project),
        )
        .route(
            "/api/projects/{id}",
            patch(projects_tasks::update_project),
        )
        .route(
            "/api/tasks",
            get(projects_tasks::list_tasks).post(projects_tasks::create_task),
        )
        .route(
            "/api/tasks/{id}",
            patch(projects_tasks::update_task).delete(projects_tasks::delete_task),
        )
        .route(
            "/api/saved-views",
            get(projects_tasks::list_saved_views).post(projects_tasks::create_saved_view),
        )
        .route(
            "/api/saved-views/{id}",
            axum::routing::delete(projects_tasks::delete_saved_view),
        )
        .route("/api/timesheet", get(projects_tasks::get_timesheet))
        .route(
            "/api/timesheet/copy-last-week",
            post(projects_tasks::copy_last_week),
        )
        .route(
            "/api/admin/staff/import/preview",
            post(admin_import::import_preview),
        )
        .route(
            "/api/admin/staff/import/commit",
            post(admin_import::import_commit),
        )
        .route(
            "/api/time-blocks",
            get(time_blocks::list_time_blocks).post(time_blocks::create_time_block),
        )
        .route(
            "/api/time-blocks/{id}",
            patch(time_blocks::update_time_block).delete(time_blocks::delete_time_block),
        )
        .route("/api/manager/team-logs", get(dashboards::team_logs))
        .route(
            "/api/admin/productivity",
            get(dashboards::admin_productivity),
        )
        .route(
            "/api/admin/ai-insights",
            get(ai_insights::admin_ai_insights),
        )
        .route(
            "/api/admin/staff-evaluations",
            get(ai_insights::admin_staff_evaluations),
        )
        .route("/api/admin/export", get(dashboards::admin_export_csv))
        .route(
            "/api/admin/tickets",
            get(tickets::list_tickets).post(tickets::create_ticket),
        )
        .route(
            "/api/admin/tickets/{id}",
            patch(tickets::update_ticket_status),
        )
        .with_state(app_state)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(middleware::from_fn(security_headers_and_request_id));

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!(%addr, "starting alphabet-tracker-backend");

    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind failed");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("server failed");
}

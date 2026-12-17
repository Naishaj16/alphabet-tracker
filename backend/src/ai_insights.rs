use crate::{
    auth::AuthUser,
    error::AppError,
    state::AppState,
    time_blocks::validate_date_range,
};
use axum::{
    extract::{Query, State},
    Json,
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct AiInsightsQuery {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TrendDirection {
    Up,
    Down,
    Flat,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct DailyMetric {
    pub work_date: NaiveDate,
    pub logged_minutes: i64,
    pub post_cutoff_edits: i64,
}

#[derive(Debug, Serialize)]
pub struct AiInsightsResponse {
    pub trend: TrendDirection,
    pub trend_delta_percent: f64,
    pub daily_metrics: Vec<DailyMetric>,
    pub advisory_insights: Vec<String>,
    pub human_review_required: bool,
}

pub fn compute_trend(daily: &[DailyMetric]) -> (TrendDirection, f64) {
    if daily.len() < 2 {
        return (TrendDirection::Flat, 0.0);
    }
    let mid = daily.len() / 2;
    let first_avg = daily[..mid]
        .iter()
        .map(|d| d.logged_minutes as f64)
        .sum::<f64>()
        / mid as f64;
    let second_avg = daily[mid..]
        .iter()
        .map(|d| d.logged_minutes as f64)
        .sum::<f64>()
        / (daily.len() - mid) as f64;

    if first_avg == 0.0 {
        return if second_avg > 0.0 {
            (TrendDirection::Up, 100.0)
        } else {
            (TrendDirection::Flat, 0.0)
        };
    }

    let delta_pct = ((second_avg - first_avg) / first_avg) * 100.0;
    let dir = if delta_pct > 5.0 {
        TrendDirection::Up
    } else if delta_pct < -5.0 {
        TrendDirection::Down
    } else {
        TrendDirection::Flat
    };
    (dir, (delta_pct * 10.0).round() / 10.0)
}

pub async fn admin_ai_insights(
    user: AuthUser,
    State(state): State<AppState>,
    Query(q): Query<AiInsightsQuery>,
) -> Result<Json<AiInsightsResponse>, AppError> {
    user.require_admin()?;
    validate_date_range(q.from, q.to)?;

    let daily_metrics = sqlx::query_as::<_, DailyMetric>(
        r#"
        SELECT work_date,
               COALESCE(SUM(EXTRACT(EPOCH FROM (end_at - start_at)) / 60), 0)::bigint AS logged_minutes,
               COUNT(*) FILTER (WHERE edited_after_cutoff = TRUE)::bigint AS post_cutoff_edits
        FROM time_blocks
        WHERE work_date BETWEEN $1 AND $2
        GROUP BY work_date
        ORDER BY work_date ASC
        "#,
    )
    .bind(q.from)
    .bind(q.to)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;

    let (trend, trend_delta_percent) = compute_trend(&daily_metrics);
    let total_logged: i64 = daily_metrics.iter().map(|d| d.logged_minutes).sum();
    let total_post_cutoff: i64 = daily_metrics.iter().map(|d| d.post_cutoff_edits).sum();

    let mut advisory_insights = Vec::new();
    match trend {
        TrendDirection::Up => advisory_insights.push(format!(
            "Logged hours trended up by {trend_delta_percent:.1}% in the second half of the selected period."
        )),
        TrendDirection::Down => advisory_insights.push(format!(
            "Logged hours trended down by {:.1}% in the second half of the selected period.",
            trend_delta_percent.abs()
        )),
        TrendDirection::Flat => advisory_insights.push(
            "Logged hours remained steady across the selected period.".to_string(),
        ),
    }
    if total_post_cutoff > 0 {
        advisory_insights.push(format!(
            "{total_post_cutoff} post-cutoff edit(s) detected; review audit logs for late-submission patterns."
        ));
    }
    if total_logged == 0 {
        advisory_insights.push("No time blocks logged in this date range.".to_string());
    }

    Ok(Json(AiInsightsResponse {
        trend,
        trend_delta_percent,
        daily_metrics,
        advisory_insights,
        human_review_required: true,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_upward_trend() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let metrics = vec![
            DailyMetric { work_date: d, logged_minutes: 100, post_cutoff_edits: 0 },
            DailyMetric { work_date: d, logged_minutes: 200, post_cutoff_edits: 0 },
        ];
        let (dir, pct) = compute_trend(&metrics);
        assert_eq!(dir, TrendDirection::Up);
        assert_eq!(pct, 100.0);
    }

    #[test]
    fn computes_downward_trend() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let metrics = vec![
            DailyMetric { work_date: d, logged_minutes: 200, post_cutoff_edits: 0 },
            DailyMetric { work_date: d, logged_minutes: 100, post_cutoff_edits: 0 },
        ];
        let (dir, pct) = compute_trend(&metrics);
        assert_eq!(dir, TrendDirection::Down);
        assert_eq!(pct, -50.0);
    }
}

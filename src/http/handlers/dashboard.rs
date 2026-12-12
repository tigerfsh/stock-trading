use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{AnalysisJob, Portfolio, Recommendation, Strategy, StrategyRun, StrategyVersion, User, Worker};

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let portfolio_count = Portfolio::query()
        .filter(Portfolio::user_id.eq(user.id))
        .count()
        .await?;

    let recent_portfolios = Portfolio::query()
        .filter(Portfolio::user_id.eq(user.id))
        .order_by(Portfolio::created_at.desc())
        .limit(5)
        .get()
        .await?;

    let run_count = StrategyRun::query()
        .filter(StrategyRun::user_id.eq(user.id))
        .count()
        .await?;

    let pending_jobs = AnalysisJob::query()
        .filter(AnalysisJob::user_id.eq(user.id))
        .filter(AnalysisJob::status.eq("pending"))
        .count()
        .await?;

    let latest_run = StrategyRun::query()
        .filter(StrategyRun::user_id.eq(user.id))
        .order_by(StrategyRun::created_at.desc())
        .first()
        .await?;

    let (latest_run_label, latest_recommendations) = match latest_run {
        Some(run) => {
            let count = Recommendation::query()
                .filter(Recommendation::strategy_run_id.eq(run.id))
                .count()
                .await?;
            let version = StrategyVersion::find(run.strategy_version_id).await?;
            let name = match version {
                Some(version) => Strategy::find(version.strategy_id)
                    .await?
                    .map(|strategy| strategy.name)
                    .unwrap_or_else(|| "未知策略".to_string()),
                None => "未知策略".to_string(),
            };
            (Some(json!({"id": run.id, "name": name, "status": run.status})), count)
        }
        None => (None, 0),
    };

    let worker_online = Worker::query().filter(Worker::status.eq("online")).exists().await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            portfolioCount => portfolio_count,
            recentPortfolios => recent_portfolios,
            runCount => run_count,
            pendingJobs => pending_jobs,
            latestRecommendations => latest_recommendations,
            latestRun => latest_run_label,
            workerOnline => worker_online,
        },
    ))
}

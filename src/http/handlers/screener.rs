use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Instrument, Recommendation, Strategy, StrategyRun, StrategyVersion, User};
use crate::services::{catalog, jobs};

#[laravel::input]
#[validate(authenticated)]
pub struct RunStrategy {
    #[validate(required)]
    pub strategy_version_id: i64,
    #[validate(required, one_of("stock", "etf", "all"))]
    pub universe: String,
    #[serde(default = "default_top_n")]
    #[validate(required, min_value(1), max_value(100))]
    pub top_n: i64,
}

fn default_top_n() -> i64 {
    20
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let strategies = catalog::published_strategies(user.id).await?;
    let runs = StrategyRun::query()
        .filter(StrategyRun::user_id.eq(user.id))
        .order_by(StrategyRun::created_at.desc())
        .limit(10)
        .get()
        .await?;

    let mut run_items = Vec::new();
    for run in runs {
        let version = StrategyVersion::find(run.strategy_version_id).await?;
        let name = match version {
            Some(version) => Strategy::find(version.strategy_id)
                .await?
                .map(|strategy| strategy.name)
                .unwrap_or_else(|| "未知策略".to_string()),
            None => "未知策略".to_string(),
        };
        run_items.push(json!({
            "id": run.id,
            "uuid": run.uuid,
            "strategy_name": name,
            "universe": run.universe,
            "top_n": run.top_n,
            "status": run.status,
            "created_at": run.created_at,
        }));
    }

    let worker_online = crate::models::Worker::query()
        .filter(crate::models::Worker::status.eq("online"))
        .exists()
        .await?;

    Ok(inertia::render(
        "screener/Index",
        props! {
            strategies,
            runs => run_items,
            workerOnline => worker_online,
        },
    ))
}

pub async fn run(user: Authenticated<User>, Valid(form): Valid<RunStrategy>) -> laravel::Result<Redirect> {
    let version = StrategyVersion::find_or_fail(form.strategy_version_id).await?;
    let strategy = Strategy::find_or_fail(version.strategy_id).await?;

    laravel::abort_unless(
        strategy.visibility == "public" || version.created_by == Some(user.id),
        403,
    )?;

    let universe = match form.universe.as_str() {
        "stock" | "etf" | "all" => form.universe.as_str(),
        _ => "all",
    };

    let payload = json!({
        "strategy_version_id": version.id,
        "strategy_id": strategy.id,
        "strategy_slug": strategy.slug,
        "strategy_name": strategy.name,
        "dsl": version.dsl_json,
        "universe": universe,
        "top_n": form.top_n,
    });

    let job = jobs::enqueue(user.id, "strategy_scan", payload).await?;
    let run_uuid = jobs::public_id();

    let run = create!(StrategyRun {
        uuid: &run_uuid,
        user_id: user.id,
        strategy_version_id: version.id,
        job_id: Some(job.id),
        universe: universe,
        top_n: form.top_n,
    })
    .await?;

    inertia::flash("status", "选股任务已进入队列，本地 Worker 上线后会自动执行。")?;

    Ok(Redirect::to(format!("/screener/runs/{}", run.id)))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    let run = StrategyRun::find_or_fail(id).await?;
    laravel::abort_unless(run.user_id == user.id, 404)?;

    let version = StrategyVersion::find_or_fail(run.strategy_version_id).await?;
    let strategy = Strategy::find_or_fail(version.strategy_id).await?;

    let recommendations = Recommendation::query()
        .filter(Recommendation::strategy_run_id.eq(run.id))
        .order_by(Recommendation::rank.asc())
        .get()
        .await?;

    let mut items = Vec::new();
    for recommendation in recommendations {
        let instrument = Instrument::find_or_fail(recommendation.instrument_id).await?;
        items.push(json!({
            "id": recommendation.id,
            "rank": recommendation.rank,
            "total_score": recommendation.total_score,
            "factor_scores": recommendation.factor_scores,
            "reason": recommendation.reason_json,
            "risk": recommendation.risk_json,
            "current_price": recommendation.current_price,
            "entry_low": recommendation.entry_low,
            "entry_high": recommendation.entry_high,
            "stop_loss": recommendation.stop_loss,
            "plan": recommendation.plan_json,
            "instrument": {
                "id": instrument.id,
                "code": instrument.code,
                "exchange": instrument.exchange,
                "name": instrument.name,
                "asset_type": instrument.asset_type,
                "industry": instrument.industry,
                "change_pct": instrument.change_pct,
            }
        }));
    }

    Ok(inertia::render(
        "screener/Show",
        props! {
            run => json!({
                "id": run.id,
                "uuid": run.uuid,
                "status": run.status,
                "universe": run.universe,
                "top_n": run.top_n,
                "summary": run.summary_json,
                "data_version": run.data_version,
                "engine_version": run.engine_version,
                "created_at": run.created_at,
            }),
            strategy => json!({
                "id": strategy.id,
                "name": strategy.name,
                "description": strategy.description,
                "version": version.version,
            }),
            recommendations => items,
        },
    ))
}

pub async fn api_status(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let run = StrategyRun::find_or_fail(id).await?;
    laravel::abort_unless(run.user_id == user.id, 404)?;

    Ok(Json(json!({
        "id": run.id,
        "status": run.status,
        "summary": run.summary_json,
        "data_version": run.data_version,
        "engine_version": run.engine_version,
    })))
}

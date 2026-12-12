use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{BacktestRun, Strategy, StrategyVersion, User};
use crate::services::{catalog, jobs};

#[laravel::input]
#[validate(authenticated)]
pub struct NewBacktest {
    #[validate(required)]
    pub strategy_version_id: i64,
    #[validate(required, date)]
    pub start_date: String,
    #[validate(required, date)]
    pub end_date: String,
    #[validate(required, min_value(1000))]
    pub initial_cash: i64,
    #[serde(default)]
    pub benchmark: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let strategies = catalog::published_strategies(user.id).await?;
    let runs = BacktestRun::query()
        .filter(BacktestRun::user_id.eq(user.id))
        .order_by(BacktestRun::created_at.desc())
        .limit(20)
        .get()
        .await?;

    let mut run_items = Vec::new();
    for run in runs {
        let version = StrategyVersion::find(run.strategy_version_id).await?;
        let strategy_name = match version {
            Some(version) => Strategy::find(version.strategy_id)
                .await?
                .map(|strategy| strategy.name)
                .unwrap_or_else(|| "未知策略".to_string()),
            None => "未知策略".to_string(),
        };

        run_items.push(json!({
            "id": run.id,
            "uuid": run.uuid,
            "strategy_name": strategy_name,
            "start_date": run.start_date,
            "end_date": run.end_date,
            "initial_cash": run.initial_cash,
            "status": run.status,
            "metrics": run.metrics_json,
            "created_at": run.created_at,
        }));
    }

    Ok(inertia::render(
        "backtests/Index",
        props! {
            strategies,
            runs => run_items,
        },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewBacktest>) -> laravel::Result<Redirect> {
    laravel::abort_unless(form.start_date < form.end_date, 422)?;

    let version = StrategyVersion::find_or_fail(form.strategy_version_id).await?;
    let strategy = Strategy::find_or_fail(version.strategy_id).await?;
    laravel::abort_unless(
        strategy.visibility == "public" || version.created_by == Some(user.id),
        403,
    )?;

    let benchmark = form.benchmark.unwrap_or_else(|| "000300".to_string());
    let payload = json!({
        "strategy_version_id": version.id,
        "strategy_id": strategy.id,
        "strategy_slug": strategy.slug,
        "strategy_name": strategy.name,
        "dsl": version.dsl_json,
        "start_date": form.start_date,
        "end_date": form.end_date,
        "initial_cash": form.initial_cash,
        "benchmark": benchmark,
    });

    let job = jobs::enqueue(user.id, "backtest", payload).await?;
    let run_uuid = jobs::public_id();
    let run = create!(BacktestRun {
        uuid: &run_uuid,
        user_id: user.id,
        strategy_version_id: version.id,
        job_id: Some(job.id),
        start_date: &form.start_date,
        end_date: &form.end_date,
        initial_cash: form.initial_cash,
    })
    .await?;

    inertia::flash("status", "回测任务已进入队列。")?;

    Ok(Redirect::to(format!("/backtests/{}", run.id)))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    let run = BacktestRun::find_or_fail(id).await?;
    laravel::abort_unless(run.user_id == user.id, 404)?;

    let version = StrategyVersion::find_or_fail(run.strategy_version_id).await?;
    let strategy = Strategy::find_or_fail(version.strategy_id).await?;

    Ok(inertia::render(
        "backtests/Show",
        props! {
            run => json!({
                "id": run.id,
                "uuid": run.uuid,
                "status": run.status,
                "start_date": run.start_date,
                "end_date": run.end_date,
                "initial_cash": run.initial_cash,
                "metrics": run.metrics_json,
                "equity_curve": run.equity_curve_json,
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
        },
    ))
}

pub async fn api_status(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let run = BacktestRun::find_or_fail(id).await?;
    laravel::abort_unless(run.user_id == user.id, 404)?;

    Ok(Json(json!({
        "id": run.id,
        "status": run.status,
        "metrics": run.metrics_json,
    })))
}

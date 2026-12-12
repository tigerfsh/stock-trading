use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::services::jobs;

use crate::models::{
    AnalysisJob, BacktestRun, DailyBar, Instrument, Recommendation, StrategyRun, TradePlan, TradePlanLevel, Worker,
};

#[laravel::input]
pub struct HeartbeatInput {
    pub worker_id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub capabilities: Vec<String>,
}

#[laravel::input]
pub struct ClaimInput {
    pub worker_id: String,
    #[serde(default)]
    pub capabilities: Vec<String>,
}

#[laravel::input]
pub struct ResultInput {
    pub worker_id: String,
    #[serde(default)]
    pub engine_version: String,
    #[serde(default)]
    pub data_version: String,
    pub result: Value,
}

#[laravel::input]
pub struct FailInput {
    pub worker_id: String,
    pub error_code: String,
    pub error_message: String,
    #[serde(default)]
    pub retryable: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RecommendationResult {
    pub code: String,
    pub exchange: String,
    pub name: String,
    pub asset_type: String,
    pub industry: Option<String>,
    pub rank: i64,
    pub total_score: f64,
    pub factor_scores: Value,
    pub reason_json: Value,
    pub risk_json: Value,
    pub current_price: i64,
    #[serde(default)]
    pub change_pct: f64,
    pub entry_low: i64,
    pub entry_high: i64,
    pub stop_loss: i64,
    #[serde(default)]
    pub plan_json: Value,
}

#[derive(Debug, Deserialize)]
struct ScanResult {
    #[serde(default)]
    summary: Value,
    #[serde(default)]
    recommendations: Vec<RecommendationResult>,
}

#[derive(Debug, Deserialize)]
struct BacktestResult {
    #[serde(default)]
    metrics: Value,
    #[serde(default)]
    equity_curve: Value,
}

#[derive(Debug, Deserialize)]
struct MarketSyncResult {
    #[serde(default)]
    summary: Value,
    #[serde(default)]
    instruments: Vec<MarketInstrumentResult>,
}

#[derive(Debug, Deserialize)]
struct MarketInstrumentResult {
    code: String,
    exchange: String,
    asset_type: String,
    name: String,
    industry: Option<String>,
    #[serde(default)]
    latest_price: i64,
    #[serde(default)]
    change_pct: f64,
    #[serde(default)]
    bars: Vec<MarketBarResult>,
}

#[derive(Debug, Deserialize)]
struct MarketBarResult {
    trade_date: String,
    open: i64,
    high: i64,
    low: i64,
    close: i64,
    volume: i64,
    amount: i64,
    #[serde(default = "default_adj_factor")]
    adj_factor: f64,
    #[serde(default)]
    is_suspended: bool,
}

fn default_adj_factor() -> f64 {
    1.0
}

fn authorize(request: &Request) -> laravel::Result<()> {
    let expected = std::env::var("WORKER_API_TOKEN")
        .ok()
        .filter(|token| !token.trim().is_empty());
    let provided = request
        .bearer_token()
        .map(str::to_owned)
        .or_else(|| request.header("x-worker-token").map(str::to_owned));

    laravel::abort_if(expected.is_none(), 503)?;
    laravel::abort_unless(
        matches!((expected.as_deref(), provided.as_deref()), (Some(a), Some(b)) if a == b),
        401,
    )?;

    Ok(())
}

pub async fn heartbeat(request: Request) -> laravel::Result<Json<Value>> {
    authorize(&request)?;
    let input: HeartbeatInput = request.parse()?;
    let capabilities = serde_json::to_value(&input.capabilities).unwrap_or_else(|_| json!([]));
    let now = laravel::now().to_string();

    let worker = Worker::find(&input.worker_id).await?;
    if let Some(mut worker) = worker {
        update!(worker {
            name: &input.name,
            version: &input.version,
            status: if input.status.is_empty() {
                "online"
            } else {
                input.status.as_str()
            },
            capabilities: capabilities.clone(),
            last_heartbeat_at: Some(now),
        })
        .await?;
    } else {
        create!(Worker {
            id: &input.worker_id,
            name: &input.name,
            version: &input.version,
            status: if input.status.is_empty() {
                "online"
            } else {
                input.status.as_str()
            },
            capabilities,
            last_heartbeat_at: Some(now),
        })
        .await?;
    }

    Ok(Json(json!({ "status": "ok" })))
}

pub async fn claim(request: Request) -> laravel::Result<Json<Value>> {
    authorize(&request)?;
    jobs::recover_expired(50).await?;
    let input: ClaimInput = request.parse()?;

    let cap_json = serde_json::to_value(&input.capabilities).unwrap_or_else(|_| json!([]));
    let now = laravel::now().to_string();
    let worker = Worker::find(&input.worker_id).await?;
    if let Some(mut worker) = worker {
        update!(worker {
            status: "online",
            capabilities: cap_json.clone(),
            last_heartbeat_at: Some(now.clone()),
        })
        .await?;
    } else {
        create!(Worker {
            id: &input.worker_id,
            name: &input.worker_id,
            version: "unknown",
            status: "online",
            capabilities: cap_json.clone(),
            last_heartbeat_at: Some(now.clone()),
        })
        .await?;
    }

    let now = laravel::now().timestamp();
    let pending = AnalysisJob::query()
        .filter(AnalysisJob::status.eq("pending"))
        .order_by(AnalysisJob::priority.desc())
        .order_by(AnalysisJob::created_at.asc())
        .limit(50)
        .get()
        .await?;

    let Some(mut job) = pending.into_iter().find(|job| jobs::is_available(job, now)) else {
        return Ok(Json(json!({ "job": null })));
    };

    let lease_until = laravel::now().to_string();
    update!(job {
        status: "claimed",
        claimed_by: Some(input.worker_id),
        lease_until: Some(lease_until),
        attempt_count: job.attempt_count + 1,
        progress: 1,
    })
    .await?;

    Ok(Json(json!({ "job": job })))
}

pub async fn progress(Params(id): Params<i64>, request: Request) -> laravel::Result<Json<Value>> {
    authorize(&request)?;
    let input: Value = request.parse()?;
    let progress = input.get("progress").and_then(Value::as_i64).unwrap_or(0).clamp(0, 100) as i32;

    let mut job = AnalysisJob::find_or_fail(id).await?;
    update!(job { progress }).await?;

    Ok(Json(json!({ "status": "ok" })))
}

pub async fn result(Params(id): Params<i64>, request: Request) -> laravel::Result<Json<Value>> {
    authorize(&request)?;
    let input: ResultInput = request.parse()?;
    let mut job = AnalysisJob::find_or_fail(id).await?;

    if job.status == "completed" {
        return Ok(Json(json!({
            "status": "completed",
            "result": job.result_json,
            "idempotent": true
        })));
    }

    let completed = match job.job_type.as_str() {
        "strategy_scan" => {
            let scan: ScanResult = serde_json::from_value(input.result.clone())
                .map_err(|error| laravel::abort_with(422, format!("invalid scan result: {error}")))?;
            process_scan(&job, &input, scan).await?
        }
        "backtest" => {
            let backtest: BacktestResult = serde_json::from_value(input.result.clone())
                .map_err(|error| laravel::abort_with(422, format!("invalid backtest result: {error}")))?;
            process_backtest(&job, &input, backtest).await?
        }
        "market_sync" => {
            let market: MarketSyncResult = serde_json::from_value(input.result.clone())
                .map_err(|error| laravel::abort_with(422, format!("invalid market sync result: {error}")))?;
            process_market_sync(market).await?
        }
        other => {
            return Err(laravel::abort_with(422, format!("unsupported job type `{other}`")));
        }
    };

    update!(job {
        status: "completed",
        progress: 100,
        result_json: Some(completed.clone()),
    })
    .await?;

    Ok(Json(json!({
        "status": "completed",
        "result": completed,
        "idempotent": false
    })))
}

pub async fn fail(Params(id): Params<i64>, request: Request) -> laravel::Result<Json<Value>> {
    authorize(&request)?;
    let input: FailInput = request.parse()?;
    let mut job = AnalysisJob::find_or_fail(id).await?;
    let can_retry = input.retryable && job.attempt_count < job.max_attempts;
    let next_status = if can_retry { "pending" } else { "failed" };
    let next_attempt_at = can_retry.then(|| jobs::next_retry_at(job.attempt_count));

    update!(job {
        status: next_status,
        error_code: Some(input.error_code),
        error_message: Some(input.error_message),
        claimed_by: None::<String>,
        lease_until: None::<String>,
        next_attempt_at,
    })
    .await?;

    Ok(Json(json!({
        "status": next_status,
        "retry_delay_seconds": if can_retry { Some(jobs::retry_delay_seconds(job.attempt_count)) } else { None }
    })))
}

async fn process_scan(job: &AnalysisJob, input: &ResultInput, scan: ScanResult) -> laravel::Result<Value> {
    let mut run = StrategyRun::query()
        .filter(StrategyRun::job_id.eq(job.id))
        .first_or_fail()
        .await?;

    let mut data_version = input.data_version.clone();
    let mut engine_version = input.engine_version.clone();
    if let Some(version) = scan.summary.get("data_version").and_then(Value::as_str) {
        data_version = version.to_string();
    }
    if let Some(version) = scan.summary.get("engine_version").and_then(Value::as_str) {
        engine_version = version.to_string();
    }

    update!(run {
        status: "completed",
        data_version: Some(data_version),
        engine_version: Some(engine_version),
        summary_json: Some(scan.summary.clone()),
    })
    .await?;

    Recommendation::query()
        .filter(Recommendation::strategy_run_id.eq(run.id))
        .delete()
        .await?;

    for rec in &scan.recommendations {
        let instrument = Instrument::query()
            .filter(Instrument::code.eq(&rec.code))
            .filter(Instrument::exchange.eq(&rec.exchange))
            .first()
            .await?;

        let instrument_id = match instrument {
            Some(mut instrument) => {
                update!(instrument {
                    name: &rec.name,
                    asset_type: &rec.asset_type,
                    industry: rec.industry.clone(),
                    latest_price: rec.current_price,
                    change_pct: rec.change_pct,
                })
                .await?;
                instrument.id
            }
            None => {
                create!(Instrument {
                    code: &rec.code,
                    exchange: &rec.exchange,
                    asset_type: &rec.asset_type,
                    name: &rec.name,
                    industry: rec.industry.clone(),
                    latest_price: rec.current_price,
                    change_pct: rec.change_pct,
                })
                .await?
                .id
            }
        };

        let recommendation = create!(Recommendation {
            strategy_run_id: run.id,
            instrument_id,
            rank: rec.rank,
            total_score: rec.total_score,
            factor_scores: rec.factor_scores.clone(),
            reason_json: rec.reason_json.clone(),
            risk_json: rec.risk_json.clone(),
            current_price: rec.current_price,
            entry_low: rec.entry_low,
            entry_high: rec.entry_high,
            stop_loss: rec.stop_loss,
            plan_json: rec.plan_json.clone(),
        })
        .await?;

        let trade_plan = create!(TradePlan {
            user_id: job.user_id.unwrap_or(run.user_id),
            recommendation_id: Some(recommendation.id),
            instrument_id,
            strategy_version_id: run.strategy_version_id,
            entry_low: Some(rec.entry_low),
            entry_high: Some(rec.entry_high),
            stop_loss: Some(rec.stop_loss),
            position_plan_json: rec.plan_json.get("position").cloned(),
        })
        .await?;

        if let Some(levels) = rec.plan_json.get("levels").and_then(Value::as_array) {
            for (sequence, level) in levels.iter().enumerate() {
                let Some(price) = level.get("price").and_then(Value::as_i64) else {
                    continue;
                };
                let level_type = level.get("level_type").and_then(Value::as_str).unwrap_or("buy");
                let position_pct = level.get("position_pct").and_then(Value::as_f64).unwrap_or(0.0);

                create!(TradePlanLevel {
                    trade_plan_id: trade_plan.id,
                    level_type,
                    sequence: sequence as i32,
                    price,
                    condition_json: level.get("condition").cloned(),
                    position_pct,
                })
                .await?;
            }
        }
    }

    Ok(json!({
        "recommendation_count": scan.recommendations.len(),
        "summary": scan.summary,
        "run_id": run.uuid,
    }))
}

async fn process_backtest(job: &AnalysisJob, input: &ResultInput, backtest: BacktestResult) -> laravel::Result<Value> {
    let mut run = BacktestRun::query()
        .filter(BacktestRun::job_id.eq(job.id))
        .first_or_fail()
        .await?;

    update!(run {
        status: "completed",
        data_version: Some(input.data_version.clone()),
        engine_version: Some(input.engine_version.clone()),
        metrics_json: Some(backtest.metrics.clone()),
        equity_curve_json: Some(backtest.equity_curve.clone()),
    })
    .await?;

    Ok(json!({
        "metrics": backtest.metrics,
        "equity_curve": backtest.equity_curve,
        "backtest_id": run.uuid,
    }))
}

async fn process_market_sync(market: MarketSyncResult) -> laravel::Result<Value> {
    let mut instrument_count = 0_i64;
    let mut bar_count = 0_i64;

    for item in market.instruments {
        let existing = Instrument::query()
            .filter(Instrument::code.eq(&item.code))
            .filter(Instrument::exchange.eq(&item.exchange))
            .first()
            .await?;

        let instrument_id = match existing {
            Some(mut instrument) => {
                update!(instrument {
                    name: &item.name,
                    asset_type: &item.asset_type,
                    industry: item.industry.clone(),
                    latest_price: item.latest_price,
                    change_pct: item.change_pct,
                })
                .await?;
                instrument.id
            }
            None => {
                create!(Instrument {
                    code: &item.code,
                    exchange: &item.exchange,
                    asset_type: &item.asset_type,
                    name: &item.name,
                    industry: item.industry.clone(),
                    latest_price: item.latest_price,
                    change_pct: item.change_pct,
                })
                .await?
                .id
            }
        };
        instrument_count += 1;

        for bar in item.bars {
            let existing_bar = DailyBar::query()
                .filter(DailyBar::instrument_id.eq(instrument_id))
                .filter(DailyBar::trade_date.eq(&bar.trade_date))
                .first()
                .await?;

            match existing_bar {
                Some(mut existing_bar) => {
                    update!(existing_bar {
                        open: bar.open,
                        high: bar.high,
                        low: bar.low,
                        close: bar.close,
                        volume: bar.volume,
                        amount: bar.amount,
                        adj_factor: bar.adj_factor,
                        is_suspended: bar.is_suspended,
                    })
                    .await?;
                }
                None => {
                    create!(DailyBar {
                        instrument_id,
                        trade_date: &bar.trade_date,
                        open: bar.open,
                        high: bar.high,
                        low: bar.low,
                        close: bar.close,
                        volume: bar.volume,
                        amount: bar.amount,
                        adj_factor: bar.adj_factor,
                        is_suspended: bar.is_suspended,
                    })
                    .await?;
                }
            }
            bar_count += 1;
        }
    }

    Ok(json!({
        "summary": market.summary,
        "instrument_count": instrument_count,
        "bar_count": bar_count,
    }))
}

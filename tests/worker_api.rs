use app::models::{AnalysisJob, Instrument, Recommendation, StrategyRun, TradePlan, TradePlanLevel, User};
use app::services::jobs;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

const TOKEN: &str = "integration-worker-token";

#[laravel::test]
async fn worker_protocol_handles_results_retries_and_expired_leases(app: Application) -> laravel::Result<()> {
    unsafe {
        std::env::set_var("WORKER_API_TOKEN", TOKEN);
    }

    app.seed(app::seeders::strategies).await;
    let user = User::factory().create().await?;

    let auth = format!("Bearer {TOKEN}");
    let heartbeat = json!({
        "worker_id": "test-worker",
        "name": "Test Worker",
        "version": "0.1.0",
        "status": "online",
        "capabilities": ["strategy_scan", "backtest", "market_sync"]
    });

    app.post("/api/internal/worker/heartbeat")
        .json(heartbeat.clone())
        .await
        .assert_unauthorized();

    app.post("/api/internal/worker/heartbeat")
        .header("Authorization", &auth)
        .json(heartbeat)
        .await
        .assert_ok();

    app.post("/screener/run")
        .acting_as(&user)
        .form([("strategy_version_id", "1"), ("universe", "all"), ("top_n", "20")])
        .await
        .assert_redirect();

    let run = StrategyRun::query()
        .filter(StrategyRun::user_id.eq(user.id))
        .first()
        .await?
        .expect("run should exist");
    let job = AnalysisJob::query()
        .filter(AnalysisJob::id.eq(run.job_id.expect("job id")))
        .first_or_fail()
        .await?;

    app.post("/api/internal/worker/jobs/claim")
        .header("Authorization", &auth)
        .json(json!({"worker_id": "test-worker", "capabilities": ["strategy_scan"]}))
        .await
        .assert_ok()
        .assert_json(json!({"job": {"id": job.id}}));

    app.post(format!("/api/internal/worker/jobs/{}/progress", job.id))
        .header("Authorization", &auth)
        .json(json!({"worker_id": "test-worker", "progress": 50, "message": "halfway"}))
        .await
        .assert_ok();

    let result_payload = json!({
        "worker_id": "test-worker",
        "engine_version": "test-engine-1.0",
        "data_version": "test-market-2026-01-01",
        "result": {
            "summary": {"matched": 1, "evaluated": 10, "data_version": "test-market-2026-01-01"},
            "recommendations": [{
                "code": "600001",
                "exchange": "SSE",
                "name": "测试股票",
                "asset_type": "stock",
                "industry": "测试行业",
                "rank": 1,
                "total_score": 88.5,
                "factor_scores": {"technical": 90.0, "liquidity": 80.0},
                "reason_json": {"summary": "命中测试策略", "matched": ["测试条件"]},
                "risk_json": {"items": [{"level": "info", "text": "测试风险"}]},
                "current_price": 1000,
                "change_pct": 1.25,
                "entry_low": 980,
                "entry_high": 1010,
                "stop_loss": 950,
                "plan_json": {
                    "targets": [1100],
                    "position": {"initial_pct": 0.3},
                    "levels": [
                        {
                            "level_type": "buy",
                            "price": 980,
                            "position_pct": 0.15,
                            "condition": "测试买入条件"
                        }
                    ]
                }
            }]
        }
    });

    app.post(format!("/api/internal/worker/jobs/{}/result", job.id))
        .header("Authorization", &auth)
        .json(result_payload.clone())
        .await
        .assert_ok()
        .assert_json(json!({"status": "completed", "idempotent": false}));

    assert_eq!(
        Recommendation::query()
            .filter(Recommendation::strategy_run_id.eq(run.id))
            .count()
            .await?,
        1
    );
    assert_eq!(
        TradePlan::query()
            .filter(TradePlan::user_id.eq(user.id))
            .count()
            .await?,
        1
    );
    assert_eq!(TradePlanLevel::query().count().await?, 1);
    assert!(
        Instrument::query()
            .filter(Instrument::code.eq("600001"))
            .exists()
            .await?
    );

    app.post(format!("/api/internal/worker/jobs/{}/result", job.id))
        .header("Authorization", &auth)
        .json(result_payload)
        .await
        .assert_ok()
        .assert_json(json!({"status": "completed", "idempotent": true}));

    assert_eq!(
        Recommendation::query()
            .filter(Recommendation::strategy_run_id.eq(run.id))
            .count()
            .await?,
        1
    );

    let retry_job = jobs::enqueue(user.id, "strategy_scan", json!({"test": true})).await?;
    app.post("/api/internal/worker/jobs/claim")
        .header("Authorization", &auth)
        .json(json!({"worker_id": "test-worker", "capabilities": ["strategy_scan"]}))
        .await
        .assert_ok()
        .assert_json(json!({"job": {"id": retry_job.id}}));

    app.post(format!("/api/internal/worker/jobs/{}/fail", retry_job.id))
        .header("Authorization", &auth)
        .json(json!({
            "worker_id": "test-worker",
            "error_code": "TEMP_FAILURE",
            "error_message": "temporary",
            "retryable": true
        }))
        .await
        .assert_ok()
        .assert_json(json!({"status": "pending"}));

    let retried = AnalysisJob::find_or_fail(retry_job.id).await?;
    assert_eq!(retried.status, "pending");
    assert!(retried.next_attempt_at.is_some());

    app.post("/api/internal/worker/jobs/claim")
        .header("Authorization", &auth)
        .json(json!({"worker_id": "test-worker", "capabilities": ["strategy_scan"]}))
        .await
        .assert_ok()
        .assert_json(json!({"job": null}));

    app.travel(31.seconds());

    app.post("/api/internal/worker/jobs/claim")
        .header("Authorization", &auth)
        .json(json!({"worker_id": "test-worker", "capabilities": ["strategy_scan"]}))
        .await
        .assert_ok()
        .assert_json(json!({"job": {"id": retry_job.id}}));

    app.travel(1.hours());

    app.post("/api/internal/worker/jobs/claim")
        .header("Authorization", &auth)
        .json(json!({"worker_id": "test-worker", "capabilities": ["strategy_scan"]}))
        .await
        .assert_ok()
        .assert_json(json!({"job": {"id": retry_job.id}}));

    let reclaimed = AnalysisJob::find_or_fail(retry_job.id).await?;
    assert_eq!(reclaimed.status, "claimed");
    assert_eq!(reclaimed.attempt_count, 3);

    app.travel(1.hours());

    app.post("/api/internal/worker/jobs/claim")
        .header("Authorization", &auth)
        .json(json!({"worker_id": "test-worker", "capabilities": ["strategy_scan"]}))
        .await
        .assert_ok()
        .assert_json(json!({"job": null}));

    let exhausted = AnalysisJob::find_or_fail(retry_job.id).await?;
    assert_eq!(exhausted.status, "failed");
    assert_eq!(exhausted.error_code.as_deref(), Some("LEASE_EXPIRED_MAX_ATTEMPTS"));

    Ok(())
}

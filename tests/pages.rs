use app::models::{AnalysisJob, BacktestRun, Portfolio, StrategyRun, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn screener_page_lists_builtin_strategies(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::strategies).await;
    let user = User::factory().create().await?;

    app.get("/screener")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("screener/Index")
        .has_count("strategies", 3);

    Ok(())
}

#[laravel::test]
async fn user_can_create_a_strategy_scan_job(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::strategies).await;
    let user = User::factory().create().await?;

    app.post("/screener/run")
        .acting_as(&user)
        .form([("strategy_version_id", "1"), ("universe", "all"), ("top_n", "20")])
        .await
        .assert_redirect();

    let run = StrategyRun::query()
        .filter(StrategyRun::user_id.eq(user.id))
        .first()
        .await?
        .expect("strategy run should exist");
    assert_eq!(run.status, "pending");

    let jobs = AnalysisJob::query()
        .filter(AnalysisJob::user_id.eq(user.id))
        .count()
        .await?;
    assert_eq!(jobs, 1);

    Ok(())
}

#[laravel::test]
async fn user_can_create_a_backtest_job(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::strategies).await;
    let user = User::factory().create().await?;

    app.post("/backtests")
        .acting_as(&user)
        .form([
            ("strategy_version_id", "2"),
            ("start_date", "2025-01-01"),
            ("end_date", "2025-12-31"),
            ("initial_cash", "100000000"),
        ])
        .await
        .assert_redirect();

    let run = BacktestRun::query()
        .filter(BacktestRun::user_id.eq(user.id))
        .first()
        .await?
        .expect("backtest should exist");
    assert_eq!(run.status, "pending");

    Ok(())
}

#[laravel::test]
async fn portfolio_detail_is_user_scoped(app: Application) -> laravel::Result<()> {
    let alice = User::factory().create().await?;
    let bob = User::factory().create().await?;

    let portfolio = create!(Portfolio {
        user_id: alice.id,
        name: "Alice 组合",
        description: Some("观察仓".to_string()),
    })
    .await?;

    app.get(format!("/portfolios/{}", portfolio.id))
        .acting_as(&alice)
        .await
        .assert_ok()
        .assert_inertia()
        .component("portfolios/Show");

    app.get(format!("/portfolios/{}", portfolio.id))
        .acting_as(&bob)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn ai_page_renders_when_not_configured(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/ai-assistant")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("ai/Index")
        .equals("configured", false);

    Ok(())
}

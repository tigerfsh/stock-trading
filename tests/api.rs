use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn the_api_reports_system_status(app: Application) {
    app.get("/api/system/status").await.assert_ok().assert_json(json!({
        "service": "a-share-strategy-lab",
        "status": "ok",
        "database": "sqlite",
        "worker_mode": "local-pull",
        "version": env!("CARGO_PKG_VERSION"),
    }));
}

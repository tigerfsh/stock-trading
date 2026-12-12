use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::worker;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/system/status", async || {
        Json(json!({
            "service": "a-share-strategy-lab",
            "status": "ok",
            "database": "sqlite",
            "worker_mode": "local-pull",
            "version": env!("CARGO_PKG_VERSION"),
        }))
    });

    route.post("/internal/worker/heartbeat", worker::heartbeat);
    route.post("/internal/worker/jobs/claim", worker::claim);
    route.post("/internal/worker/jobs/{id}/progress", worker::progress);
    route.post("/internal/worker/jobs/{id}/result", worker::result);
    route.post("/internal/worker/jobs/{id}/fail", worker::fail);
}

use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;
use crate::services::jobs;

pub async fn sync(user: Authenticated<User>) -> laravel::Result<Redirect> {
    jobs::enqueue(user.id, "market_sync", json!({ "limit_per_instrument": 160 })).await?;

    inertia::flash("status", "行情快照同步任务已创建。")?;

    Ok(Redirect::to("/screener"))
}

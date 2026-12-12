use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{StrategyVersion, User};

pub async fn publish(user: Authenticated<User>, Params(version_id): Params<i64>) -> laravel::Result<Redirect> {
    let mut version = StrategyVersion::find_or_fail(version_id).await?;
    laravel::abort_unless(version.created_by == Some(user.id), 404)?;
    laravel::abort_unless(version.status == "draft", 422)?;

    update!(version { status: "published" }).await?;
    inertia::flash("status", "策略草稿已发布。建议先运行回测确认表现。")?;

    Ok(Redirect::to("/screener"))
}

use serde_json::{Value, json};

use crate::models::{Strategy, StrategyVersion};

pub async fn published_strategies(user_id: i64) -> laravel::Result<Vec<Value>> {
    let public = Strategy::query()
        .filter(Strategy::visibility.eq("public"))
        .order_by(Strategy::name.asc())
        .get()
        .await?;
    let owned = Strategy::query()
        .filter(Strategy::owner_user_id.eq(user_id))
        .order_by(Strategy::created_at.desc())
        .get()
        .await?;

    let mut strategies = public;
    for strategy in owned {
        if !strategies.iter().any(|item| item.id == strategy.id) {
            strategies.push(strategy);
        }
    }

    let mut items = Vec::new();
    for strategy in strategies {
        let Some(version) = StrategyVersion::query()
            .filter(StrategyVersion::strategy_id.eq(strategy.id))
            .filter(StrategyVersion::status.is_in(["published", "draft"]))
            .order_by(StrategyVersion::version.desc())
            .first()
            .await?
        else {
            continue;
        };

        items.push(json!({
            "id": strategy.id,
            "name": strategy.name,
            "slug": strategy.slug,
            "description": strategy.description,
            "asset_scope": strategy.asset_scope,
            "owner_user_id": strategy.owner_user_id,
            "is_owner": strategy.owner_user_id == Some(user_id),
            "version_id": version.id,
            "version": version.version,
            "version_status": version.status,
            "dsl": version.dsl_json,
        }));
    }

    Ok(items)
}

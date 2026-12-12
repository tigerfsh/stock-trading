use laravel::db::seeder;
use laravel::model::create;
use serde_json::json;

use crate::models::{Strategy, StrategyVersion};

#[seeder]
pub async fn strategies() -> laravel::Result<()> {
    let definitions = [
        (
            "small-bullish",
            "碎步小阳",
            "连续小阳线、温和放量、沿短期均线缓慢上行的趋势候选。",
            json!({
                "schema_version": "1.0",
                "strategy": "small_bullish",
                "params": {
                    "lookback_days": 5,
                    "min_up_days": 4,
                    "min_daily_return_pct": 0.2,
                    "max_daily_return_pct": 3.0,
                    "ma_window": 20,
                    "max_distance_ma_pct": 8.0,
                    "volume_ratio_max": 2.5,
                    "volatility_max": 4.0
                }
            }),
        ),
        (
            "ascending-channel",
            "上升通道",
            "用线性回归识别稳定上升通道，在通道中下部寻找观察机会。",
            json!({
                "schema_version": "1.0",
                "strategy": "ascending_channel",
                "params": {
                    "channel_window": 60,
                    "min_slope": 0.001,
                    "min_r_squared": 0.7,
                    "max_channel_position": 0.75
                }
            }),
        ),
        (
            "trend-pullback",
            "趋势回踩",
            "中期趋势向上，缩量回踩 MA20 后重新企稳的候选。",
            json!({
                "schema_version": "1.0",
                "strategy": "trend_pullback",
                "params": {
                    "fast_ma": 20,
                    "slow_ma": 60,
                    "pullback_tolerance_pct": 3.0,
                    "volume_shrink_ratio": 0.8,
                    "confirmation_days": 2
                }
            }),
        ),
    ];

    for (slug, name, description, dsl) in definitions {
        let strategy = Strategy::query().filter(Strategy::slug.eq(slug)).first().await?;

        let strategy_id = match strategy {
            Some(strategy) => strategy.id,
            None => {
                create!(Strategy {
                    name,
                    slug,
                    description,
                    asset_scope: "all",
                    visibility: "public",
                    is_system: true,
                })
                .await?
                .id
            }
        };

        let existing_version = StrategyVersion::query()
            .filter(StrategyVersion::strategy_id.eq(strategy_id))
            .filter(StrategyVersion::version.eq(1_i64))
            .first()
            .await?;

        if existing_version.is_none() {
            create!(StrategyVersion {
                strategy_id,
                version: 1_i64,
                status: "published",
                dsl_json: dsl,
                schema_version: "1.0",
            })
            .await?;
        }
    }

    Ok(())
}

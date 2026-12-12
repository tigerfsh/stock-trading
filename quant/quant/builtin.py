from __future__ import annotations


def dsl_for(slug: str) -> dict:
    strategies = {
        "small-bullish": {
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
                "volatility_max": 4.0,
            },
        },
        "ascending-channel": {
            "schema_version": "1.0",
            "strategy": "ascending_channel",
            "params": {
                "channel_window": 60,
                "min_slope": 0.001,
                "min_r_squared": 0.7,
                "max_channel_position": 0.75,
            },
        },
        "trend-pullback": {
            "schema_version": "1.0",
            "strategy": "trend_pullback",
            "params": {
                "fast_ma": 20,
                "slow_ma": 60,
                "pullback_tolerance_pct": 3.0,
                "volume_shrink_ratio": 0.8,
                "confirmation_days": 2,
            },
        },
    }
    return strategies[slug]

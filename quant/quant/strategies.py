from __future__ import annotations

import math

import pandas as pd

from .indicators import Snapshot, normalized, snapshot
from .plans import build_trade_plan


STRATEGY_LABELS = {
    "small_bullish": "碎步小阳",
    "ascending_channel": "上升通道",
    "trend_pullback": "趋势回踩",
}


def strategy_key(dsl: dict) -> str:
    return dsl.get("strategy") or dsl.get("slug") or "small_bullish"


def strategy_params(dsl: dict) -> dict:
    return dsl.get("params", {})


def match_small_bullish(snap: Snapshot, params: dict) -> tuple[bool, list[str], list[str]]:
    reasons: list[str] = []
    failures: list[str] = []
    min_up = int(params.get("min_up_days", 4))
    min_ret = float(params.get("min_daily_return_pct", 0.2))
    max_ret = float(params.get("max_daily_return_pct", 3.0))
    max_dist = float(params.get("max_distance_ma_pct", 8.0))
    max_volume = float(params.get("volume_ratio_max", 2.5))
    max_volatility = float(params.get("volatility_max", 4.0))

    if snap.recent_up_days >= min_up:
        reasons.append(f"近 5 日有 {snap.recent_up_days} 日小阳线")
    else:
        failures.append("小阳线数量不足")
    if snap.close > snap.ma20:
        reasons.append("收盘价站上 MA20")
    else:
        failures.append("收盘价低于 MA20")
    if snap.ma20_slope_pct > 0:
        reasons.append("MA20 斜率向上")
    else:
        failures.append("MA20 斜率向下")
    if 0 <= snap.distance_ma20_pct <= max_dist:
        reasons.append(f"距离 MA20 为 {snap.distance_ma20_pct:.2f}%")
    else:
        failures.append("价格偏离 MA20 过大")
    if snap.volume_ratio <= max_volume:
        reasons.append(f"量比为 {snap.volume_ratio:.2f}，未出现异常巨量")
    else:
        failures.append("成交量异常放大")
    if snap.volatility_pct <= max_volatility * 10:
        reasons.append(f"年化波动率 {snap.volatility_pct:.1f}%，处于可控区间")
    else:
        failures.append("波动率过高")
    if snap.amount_20d >= 20_000_000 * 100:
        reasons.append("近 20 日成交额满足流动性要求")
    else:
        failures.append("流动性不足")

    matched = (
        snap.recent_up_days >= min_up
        and snap.recent_small_bullish
        and snap.close > snap.ma20
        and snap.ma20_slope_pct > 0
        and 0 <= snap.distance_ma20_pct <= max_dist
        and snap.volume_ratio <= max_volume
        and snap.volatility_pct <= max_volatility * 10
        and snap.amount_20d >= 20_000_000 * 100
    )
    return matched, reasons, failures


def match_ascending_channel(snap: Snapshot, params: dict) -> tuple[bool, list[str], list[str]]:
    reasons: list[str] = []
    failures: list[str] = []
    min_slope = float(params.get("min_slope", 0.001)) * 100
    min_r2 = float(params.get("min_r_squared", 0.7))
    max_position = float(params.get("max_channel_position", 0.75))

    if snap.channel_slope_pct >= min_slope:
        reasons.append(f"60 日回归斜率为 {snap.channel_slope_pct:.3f}%")
    else:
        failures.append("上升斜率不足")
    if snap.channel_r_squared >= min_r2:
        reasons.append(f"趋势拟合 R² 为 {snap.channel_r_squared:.2f}")
    else:
        failures.append("趋势拟合度不足")
    if snap.channel_position <= max_position:
        reasons.append(f"价格位于通道 {snap.channel_position:.0%} 位置")
    else:
        failures.append("价格接近通道上轨，追高风险偏高")
    if snap.amount_20d >= 20_000_000 * 100:
        reasons.append("成交额满足流动性要求")
    else:
        failures.append("流动性不足")

    matched = (
        snap.channel_slope_pct >= min_slope
        and snap.channel_r_squared >= min_r2
        and snap.channel_position <= max_position
        and snap.amount_20d >= 20_000_000 * 100
    )
    return matched, reasons, failures


def match_trend_pullback(snap: Snapshot, params: dict) -> tuple[bool, list[str], list[str]]:
    reasons: list[str] = []
    failures: list[str] = []
    tolerance = float(params.get("pullback_tolerance_pct", 3.0))
    shrink_ratio = float(params.get("volume_shrink_ratio", 0.8))

    if snap.close > snap.ma60:
        reasons.append("价格位于 MA60 上方")
    else:
        failures.append("中期趋势未站稳 MA60")
    if snap.ma20 > snap.ma60:
        reasons.append("MA20 位于 MA60 上方，多头排列")
    else:
        failures.append("均线未形成多头排列")
    if abs(snap.distance_ma20_pct) <= tolerance:
        reasons.append(f"价格回踩 MA20 附近，偏离 {snap.distance_ma20_pct:.2f}%")
    else:
        failures.append("尚未回踩到目标均线附近")
    if snap.volume_ratio <= shrink_ratio:
        reasons.append(f"回踩缩量，量比 {snap.volume_ratio:.2f}")
    else:
        failures.append("回踩未缩量")
    if snap.amount_20d >= 20_000_000 * 100:
        reasons.append("成交额满足流动性要求")
    else:
        failures.append("流动性不足")

    matched = (
        snap.close > snap.ma60
        and snap.ma20 > snap.ma60
        and abs(snap.distance_ma20_pct) <= tolerance
        and snap.volume_ratio <= shrink_ratio
        and snap.amount_20d >= 20_000_000 * 100
    )
    return matched, reasons, failures


def evaluate(
    instrument: dict,
    frame: pd.DataFrame,
    dsl: dict,
    universe: str,
    top_n: int,
) -> list[dict]:
    if universe != "all" and instrument["asset_type"] != universe:
        return []

    asset_type = instrument["asset_type"]
    if asset_type not in {"stock", "etf"}:
        return []

    snap = snapshot(frame)
    if snap is None:
        return []

    key = strategy_key(dsl)
    params = strategy_params(dsl)
    matchers = {
        "small_bullish": match_small_bullish,
        "ascending_channel": match_ascending_channel,
        "trend_pullback": match_trend_pullback,
    }
    matcher = matchers.get(key)
    if matcher is None:
        return []

    matched, reasons, failures = matcher(snap, params)
    if not matched:
        return []

    technical = (
        normalized(snap.channel_r_squared, 0.3, 0.95) * 0.35
        + normalized(snap.channel_slope_pct, -0.05, 0.45) * 0.30
        + (1.0 - normalized(abs(snap.distance_ma20_pct), 0.0, 10.0)) * 0.20
        + normalized(snap.volume_ratio, 0.5, 2.5) * 0.15
    )
    growth = float(instrument.get("growth_score", 0.5))
    quality = float(instrument.get("quality_score", 0.5))
    liquidity = normalized(math.log10(max(snap.amount_20d, 1.0)), 7.0, 10.0)
    momentum = normalized(snap.return_60d_pct, -15.0, 35.0)
    risk = 1.0 - normalized(snap.volatility_pct, 12.0, 70.0)

    if asset_type == "stock":
        weighted = (
            technical * 0.40
            + ((growth + quality) / 2.0) * 0.20
            + liquidity * 0.15
            + momentum * 0.15
            + risk * 0.10
        )
    else:
        weighted = (
            technical * 0.45
            + liquidity * 0.30
            + momentum * 0.15
            + risk * 0.10
        )

    factor_scores = {
        "technical": round(technical * 100, 1),
        "growth": round(((growth + quality) / 2.0) * 100, 1),
        "liquidity": round(liquidity * 100, 1),
        "momentum": round(momentum * 100, 1),
        "risk": round(risk * 100, 1),
    }
    total_score = round(weighted * 100, 2)
    current_price = int(round(snap.close))
    plan = build_trade_plan(
        current_price=current_price,
        atr=snap.atr,
        stop_price=min(snap.channel_low, snap.ma20 * 0.97),
        asset_type=asset_type,
    )

    risk_items = [
        {"level": "medium", "text": f"年化波动率约 {snap.volatility_pct:.1f}%"},
        {"level": "medium", "text": "策略信号基于日线，盘中波动可能触发更早止损"},
        {"level": "info", "text": "数据为本地日线快照，需关注停牌、除权和公告风险"},
    ]
    if snap.distance_ma20_pct > 6:
        risk_items.append({"level": "high", "text": "短线偏离均线较远，追高风险上升"})

    return [
        {
            "code": instrument["code"],
            "exchange": instrument["exchange"],
            "name": instrument["name"],
            "asset_type": asset_type,
            "industry": instrument.get("industry"),
            "total_score": total_score,
            "factor_scores": factor_scores,
            "reason_json": {
                "summary": f"命中{STRATEGY_LABELS.get(key, key)}策略",
                "matched": reasons,
                "unmatched": failures,
            },
            "risk_json": {"items": risk_items},
            "current_price": current_price,
            "change_pct": round(
                (frame["close"].iloc[-1] / frame["close"].iloc[-2] - 1.0) * 100,
                2,
            )
            if len(frame) >= 2
            else 0.0,
            "entry_low": plan["entry_zone"][0],
            "entry_high": plan["entry_zone"][1],
            "stop_loss": plan["stop_loss"],
            "plan_json": plan,
            "_snapshot": snap,
        }
    ]


def rank_candidates(candidates: list[dict], top_n: int) -> list[dict]:
    candidates.sort(key=lambda item: item["total_score"], reverse=True)
    chosen = candidates[:top_n]
    for rank, item in enumerate(chosen, start=1):
        item["rank"] = rank
        item.pop("_snapshot", None)
    return chosen

from __future__ import annotations

import copy
from datetime import date
from itertools import product

from .backtest import run_backtest
from .strategies import strategy_key


def parameter_grid(strategy: str) -> list[dict]:
    if strategy == "small_bullish":
        return [
            {"min_up_days": up, "max_distance_ma_pct": distance, "volume_ratio_max": volume}
            for up, distance, volume in product([3, 4, 5], [6.0, 8.0, 10.0], [2.0, 2.5, 3.0])
        ]
    if strategy == "ascending_channel":
        return [
            {"min_r_squared": r2, "max_channel_position": position}
            for r2, position in product([0.6, 0.7, 0.8], [0.65, 0.75, 0.85])
        ]
    if strategy == "trend_pullback":
        return [
            {"pullback_tolerance_pct": tolerance, "volume_shrink_ratio": shrink}
            for tolerance, shrink in product([2.0, 3.0, 4.0], [0.7, 0.8, 0.9])
        ]
    return []


def score(metrics: dict) -> float:
    total_return = float(metrics.get("total_return_pct") or 0.0)
    max_drawdown = float(metrics.get("max_drawdown_pct") or 0.0)
    sharpe = float(metrics.get("sharpe") or 0.0)
    # Penalize drawdown and reward risk-adjusted returns. This only ranks candidates;
    # it does not publish a strategy or replace out-of-sample validation.
    return total_return - max_drawdown * 0.7 + sharpe * 3.0


def run_optimization(
    engine,
    base_dsl: dict,
    start_date: date,
    end_date: date,
    initial_cash: int = 100_000_000,
    max_runs: int | None = None,
) -> dict:
    key = strategy_key(base_dsl)
    candidates = parameter_grid(key)
    if max_runs:
        candidates = candidates[:max_runs]

    results = []
    for index, params in enumerate(candidates, start=1):
        dsl = copy.deepcopy(base_dsl)
        dsl.setdefault("params", {}).update(params)
        try:
            backtest = run_backtest(
                engine,
                dsl,
                start_date=start_date,
                end_date=end_date,
                initial_cash=initial_cash,
            )
            metrics = backtest["metrics"]
            results.append(
                {
                    "candidate": index,
                    "params": params,
                    "score": round(score(metrics), 4),
                    "metrics": metrics,
                }
            )
        except Exception as error:  # noqa: BLE001 - report candidate failures
            results.append(
                {
                    "candidate": index,
                    "params": params,
                    "score": None,
                    "error": str(error),
                }
            )

    results.sort(key=lambda item: item["score"] if item["score"] is not None else -10_000, reverse=True)
    return {
        "strategy": key,
        "start_date": start_date.isoformat(),
        "end_date": end_date.isoformat(),
        "candidate_count": len(results),
        "results": results,
        "warning": "参数优化结果仅用于候选筛选，必须经过样本外和 walk-forward 验证后才能发布。",
    }

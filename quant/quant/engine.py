from __future__ import annotations

from datetime import date

import pandas as pd
from sqlalchemy.engine import Engine

from .db import load_bars, load_instruments, load_trading_calendar
from .strategies import evaluate, rank_candidates, strategy_key


def scan(
    engine: Engine,
    dsl: dict,
    universe: str = "all",
    top_n: int = 20,
) -> dict:
    asset_types = None if universe == "all" else [universe]
    instruments = load_instruments(engine, asset_types)
    if not instruments:
        raise RuntimeError(
            "本地行情库为空。请先执行 `uv run python -m quant seed-demo`，"
            "或接入 AkShare/Baostock 导入真实数据。"
        )

    frames = load_bars(engine, [item["id"] for item in instruments])
    if frames.empty:
        raise RuntimeError("本地行情库没有日线数据。")

    calendar = load_trading_calendar(engine)
    calendar_latest = calendar[-1] if calendar else None
    candidates: list[dict] = []
    evaluated = 0
    skipped_stale = 0
    skipped_suspended = 0
    for instrument in instruments:
        frame = frames[frames["instrument_id"] == instrument["id"]].sort_values("trade_date")
        if len(frame) < 70:
            continue
        tradable = frame[
            (~frame["is_suspended"].astype(bool)) & (frame["volume"] > 0)
        ].copy()
        if tradable.empty:
            skipped_suspended += 1
            continue
        latest_for_instrument = pd.Timestamp(tradable["trade_date"].iloc[-1]).date()
        if calendar_latest is not None and latest_for_instrument < calendar_latest:
            skipped_stale += 1
            continue
        evaluated += 1
        candidates.extend(evaluate(instrument, tradable, dsl, universe, top_n))

    recommendations = rank_candidates(candidates, top_n)
    latest_date = calendar_latest or frames["trade_date"].max()
    latest_label = (
        latest_date.isoformat()
        if hasattr(latest_date, "isoformat")
        else str(latest_date)
    )

    return {
        "engine_version": "quant-engine-0.1.0",
        "data_version": f"market-{latest_label}",
        "summary": {
            "strategy": strategy_key(dsl),
            "universe": universe,
            "evaluated": evaluated,
            "skipped_stale": skipped_stale,
            "skipped_suspended": skipped_suspended,
            "matched": len(candidates),
            "returned": len(recommendations),
            "data_version": f"market-{latest_label}",
            "engine_version": "quant-engine-0.1.0",
            "as_of_date": latest_label,
            "source": "local-demo-or-database",
        },
        "recommendations": recommendations,
    }


def emit_support_snapshot(engine: Engine) -> dict:
    from .db import daily_bars, instruments, select

    with engine.connect() as connection:
        instrument_count = connection.execute(
            select(instruments.c.id)
        ).all()
        latest = connection.execute(
            select(daily_bars.c.trade_date).order_by(daily_bars.c.trade_date.desc()).limit(1)
        ).scalar_one_or_none()

    return {
        "instrument_count": len(instrument_count),
        "latest_trade_date": latest.date().isoformat() if hasattr(latest, "date") else str(latest),
        "today": date.today().isoformat(),
    }

from __future__ import annotations

import pandas as pd
from sqlalchemy.engine import Engine

from .db import load_bars, load_instruments


def build_market_snapshot(engine: Engine, limit_per_instrument: int = 160) -> dict:
    instruments = load_instruments(engine, ["stock", "etf"])
    bars = load_bars(engine, [item["id"] for item in instruments])
    if bars.empty:
        raise RuntimeError("本地行情库没有日线数据。")

    latest_date = bars["trade_date"].max()
    result_instruments = []
    total_bars = 0
    for instrument in instruments:
        frame = bars[bars["instrument_id"] == instrument["id"]].sort_values("trade_date")
        frame = frame.tail(limit_per_instrument)
        if frame.empty:
            continue
        latest = frame.iloc[-1]
        previous = frame.iloc[-2] if len(frame) > 1 else latest
        change_pct = (
            (float(latest["close"]) / float(previous["close"]) - 1.0) * 100
            if float(previous["close"])
            else 0.0
        )
        rows = []
        for row in frame.itertuples(index=False):
            rows.append(
                {
                    "trade_date": row.trade_date.date().isoformat()
                    if hasattr(row.trade_date, "date")
                    else str(row.trade_date),
                    "open": int(row.open),
                    "high": int(row.high),
                    "low": int(row.low),
                    "close": int(row.close),
                    "volume": int(row.volume),
                    "amount": int(row.amount),
                    "adj_factor": 1.0,
                    "is_suspended": bool(getattr(row, "is_suspended", False)),
                }
            )
        total_bars += len(rows)
        result_instruments.append(
            {
                "code": instrument["code"],
                "exchange": instrument["exchange"],
                "asset_type": instrument["asset_type"],
                "name": instrument["name"],
                "industry": instrument.get("industry"),
                "latest_price": int(latest["close"]),
                "change_pct": round(change_pct, 2),
                "bars": rows,
            }
        )

    latest_label = (
        latest_date.date().isoformat()
        if hasattr(latest_date, "date")
        else str(latest_date)
    )
    return {
        "engine_version": "quant-engine-0.1.0",
        "data_version": f"market-{latest_label}",
        "summary": {
            "instrument_count": len(result_instruments),
            "bar_count": total_bars,
            "latest_trade_date": latest_label,
            "limit_per_instrument": limit_per_instrument,
        },
        "instruments": result_instruments,
    }

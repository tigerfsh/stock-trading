from __future__ import annotations

import pandas as pd
from sqlalchemy.engine import Engine

from .db import load_bars, load_instruments, load_trading_calendar


def validate_market_data(engine: Engine) -> dict:
    instruments = load_instruments(engine, ["stock", "etf"])
    bars = load_bars(engine, [item["id"] for item in instruments])
    calendar = set(load_trading_calendar(engine))
    issues: list[dict] = []

    if not calendar:
        issues.append(
            {
                "code": "CALENDAR_MISSING",
                "severity": "error",
                "message": "交易日历为空，无法校验停牌和缺失行情。",
            }
        )

    if bars.empty:
        return {"status": "failed", "issues": issues, "instrument_count": 0, "bar_count": 0}

    invalid_ohlc = bars[(bars["high"] < bars["low"]) | (bars["close"] <= 0)]
    for row in invalid_ohlc.head(50).itertuples(index=False):
        issues.append(
            {
                "code": "INVALID_OHLC",
                "severity": "error",
                "instrument_id": int(row.instrument_id),
                "trade_date": pd.Timestamp(row.trade_date).date().isoformat(),
                "message": "OHLC 价格关系非法。",
            }
        )

    suspended_volume = bars[bars["is_suspended"].astype(bool) & (bars["volume"] > 0)]
    for row in suspended_volume.head(50).itertuples(index=False):
        issues.append(
            {
                "code": "SUSPENDED_WITH_VOLUME",
                "severity": "warning",
                "instrument_id": int(row.instrument_id),
                "trade_date": pd.Timestamp(row.trade_date).date().isoformat(),
                "message": "标的标记为停牌但成交量大于 0。",
            }
        )

    if calendar:
        off_calendar = bars[~bars["trade_date"].dt.date.isin(calendar)]
        for row in off_calendar.head(50).itertuples(index=False):
            issues.append(
                {
                    "code": "NON_TRADING_DAY_BAR",
                    "severity": "error",
                    "instrument_id": int(row.instrument_id),
                    "trade_date": pd.Timestamp(row.trade_date).date().isoformat(),
                    "message": "该日期不在交易日历中。",
                }
            )

    latest_trade_date = max(calendar) if calendar else bars["trade_date"].max().date()
    stale_instruments = 0
    for instrument in instruments:
        frame = bars[bars["instrument_id"] == instrument["id"]]
        if frame.empty:
            stale_instruments += 1
            continue
        last_date = pd.Timestamp(frame["trade_date"].max()).date()
        if calendar and last_date < latest_trade_date:
            # A missing latest bar is valid for a suspended or delisted instrument.
            stale_instruments += 1

    errors = sum(1 for issue in issues if issue["severity"] == "error")
    warnings = sum(1 for issue in issues if issue["severity"] == "warning")
    return {
        "status": "failed" if errors else ("warning" if warnings else "ok"),
        "instrument_count": len(instruments),
        "bar_count": len(bars),
        "trading_day_count": len(calendar),
        "latest_trade_date": latest_trade_date.isoformat(),
        "stale_instrument_count": stale_instruments,
        "error_count": errors,
        "warning_count": warnings,
        "issues": issues,
    }

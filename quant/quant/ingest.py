from __future__ import annotations

from datetime import date, timedelta

from .db import initialize, replace_bars, upsert_instruments
from .providers import fetch_akshare_bars, fetch_akshare_universe, fetch_baostock_bars


def ingest(
    engine,
    source: str,
    codes: list[str],
    asset_type: str,
    start_date: date,
    end_date: date,
    limit: int | None = None,
) -> dict:
    instrument_rows: list[dict] = []
    if not codes and source == "akshare":
        instrument_rows = fetch_akshare_universe(asset_type=asset_type, limit=limit)
        codes = [row["code"] for row in instrument_rows]
    elif not codes:
        raise RuntimeError("Baostock 数据源需要显式传入股票/ETF 代码列表。")

    if not instrument_rows:
        for code in codes:
            instrument_rows.append(
                {
                    "code": code,
                    "exchange": "SSE" if code.startswith(("6", "5", "9")) else "SZSE",
                    "asset_type": asset_type,
                    "name": code,
                    "industry": None,
                    "status": "active",
                    "market_cap": 0,
                    "growth_score": 0.5,
                    "quality_score": 0.5,
                }
            )

    engine_ = initialize(engine)
    upsert_instruments(engine_, instrument_rows)
    by_code = {row["code"]: row for row in instrument_rows}
    from sqlalchemy import select
    from .db import instruments

    with engine_.connect() as connection:
        stored = {
            row.code: row.id
            for row in connection.execute(select(instruments.c.id, instruments.c.code))
        }

    total_bars = 0
    failed: list[str] = []
    for code in codes:
        try:
            if source == "akshare":
                frame = fetch_akshare_bars(code, asset_type, start_date, end_date)
            elif source == "baostock":
                frame = fetch_baostock_bars(code, asset_type, start_date, end_date)
            else:
                raise RuntimeError(f"未知数据源: {source}")
            # Providers return yuan; the engine stores prices in cents.
            frame = frame.copy()
            for column in ["open", "high", "low", "close"]:
                frame[column] = (frame[column].astype(float) * 100).round().astype("int64")
            frame["volume"] = frame["volume"].astype("int64")
            frame["amount"] = (frame["amount"].astype(float) * 100).round().astype("int64")
            replace_bars(engine_, stored[code], frame)
            total_bars += len(frame)
        except Exception as error:  # noqa: BLE001 - aggregate provider failures
            failed.append(f"{code}: {error}")

    return {
        "source": source,
        "asset_type": asset_type,
        "instruments": len(codes),
        "bars": total_bars,
        "failed": failed,
        "start_date": start_date.isoformat(),
        "end_date": end_date.isoformat(),
    }


def default_dates() -> tuple[date, date]:
    end = date.today()
    return end - timedelta(days=365 * 3), end

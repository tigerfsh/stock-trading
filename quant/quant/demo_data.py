from __future__ import annotations

from datetime import date

import numpy as np
import pandas as pd

from sqlalchemy import select

from .db import engine, initialize, replace_bars, replace_trading_calendar, upsert_instruments


STOCK_INDUSTRIES = ["银行", "电子", "医药", "电力设备", "食品饮料", "汽车", "计算机", "有色金属"]
ETF_NAMES = [
    ("510300", "沪深300ETF", "沪深300"),
    ("510500", "中证500ETF", "中证500"),
    ("159915", "创业板ETF", "创业板指"),
    ("512100", "中证1000ETF", "中证1000"),
    ("588000", "科创50ETF", "科创50"),
    ("512880", "证券ETF", "证券公司"),
    ("515030", "新能源车ETF", "新能源车"),
    ("512690", "酒ETF", "中证酒"),
    ("516160", "新能源ETF", "新能源"),
    ("159949", "创业板50ETF", "创业板50"),
]


def _stock_universe(count: int = 60) -> list[dict]:
    rows: list[dict] = []
    rng = np.random.default_rng(42)
    for index in range(count):
        if index < 30:
            code = f"60{index + 1:04d}"
            exchange = "SSE"
        else:
            code = f"{index - 29:06d}"
            exchange = "SZSE"
        rows.append(
            {
                "code": code,
                "exchange": exchange,
                "asset_type": "stock",
                "name": f"示例{STOCK_INDUSTRIES[index % len(STOCK_INDUSTRIES)]}{index + 1:02d}",
                "industry": STOCK_INDUSTRIES[index % len(STOCK_INDUSTRIES)],
                "status": "active",
                "market_cap": int(rng.uniform(8_000_000_000, 220_000_000_000)),
                "growth_score": round(float(rng.uniform(0.25, 0.95)), 4),
                "quality_score": round(float(rng.uniform(0.25, 0.95)), 4),
            }
        )
    return rows


def _etf_universe() -> list[dict]:
    rng = np.random.default_rng(84)
    rows: list[dict] = []
    for index, (code, name, industry) in enumerate(ETF_NAMES):
        exchange = "SSE" if code.startswith("5") else "SZSE"
        rows.append(
            {
                "code": code,
                "exchange": exchange,
                "asset_type": "etf",
                "name": name,
                "industry": industry,
                "status": "active",
                "market_cap": int(rng.uniform(2_000_000_000, 80_000_000_000)),
                "growth_score": round(float(rng.uniform(0.35, 0.85)), 4),
                "quality_score": round(float(rng.uniform(0.4, 0.95)), 4),
            }
        )
    return rows


def _bars_for(code: str, kind: str, seed: int, periods: int = 320) -> pd.DataFrame:
    rng = np.random.default_rng(seed)
    dates = pd.bdate_range(end=date.today(), periods=periods)
    base_price = float(rng.uniform(600, 9000))
    returns = rng.normal(0.0002, 0.016, periods)

    if kind == "small_bullish":
        for offset, daily in enumerate([0.004, 0.006, 0.008, 0.005, 0.007, 0.003, 0.009, 0.004]):
            returns[-8 + offset] = daily + rng.normal(0, 0.0008)
    elif kind == "channel":
        returns[-60:] = rng.normal(0.0022, 0.0055, 60)
    elif kind == "pullback":
        returns[-25:-5] = rng.normal(0.0040, 0.0060, 20)
        returns[-5:] = rng.normal(-0.0045, 0.0025, 5)

    closes = pd.Series(base_price * np.cumprod(1 + returns), dtype=float)
    opens = closes.shift(1).fillna(base_price) * (1 + rng.normal(0, 0.003, periods))
    highs = np.maximum(opens, closes) * (1 + rng.uniform(0.001, 0.012, periods))
    lows = np.minimum(opens, closes) * (1 - rng.uniform(0.001, 0.012, periods))
    volumes = rng.uniform(500_000, 4_000_000, periods)
    if kind == "small_bullish":
        volumes[-8:] *= np.linspace(1.15, 1.65, 8)
    if kind == "pullback":
        volumes[-5:] *= 0.65

    return pd.DataFrame(
        {
            "trade_date": dates,
            "open": np.maximum((opens * 100).round().astype(np.int64), 1),
            "high": np.maximum((highs * 100).round().astype(np.int64), 1),
            "low": np.maximum((lows * 100).round().astype(np.int64), 1),
            "close": np.maximum((closes * 100).round().astype(np.int64), 1),
            "volume": volumes.round().astype(np.int64),
            "amount": (closes * 100 * volumes).round().astype(np.int64),
        }
    )


def seed_demo() -> dict:
    engine_ = initialize(engine())
    stock_rows = _stock_universe()
    etf_rows = _etf_universe()
    rows = stock_rows + etf_rows
    upsert_instruments(engine_, rows)

    from .db import instruments

    with engine_.connect() as connection:
        stored = [dict(row._mapping) for row in connection.execute(select(instruments))]
    by_key = {(row["code"], row["exchange"]): row for row in stored}

    generated_dates = []
    for index, row in enumerate(rows):
        kind = ["small_bullish", "channel", "pullback", "random"][index % 4]
        frame = _bars_for(row["code"], kind, seed=1000 + index)
        generated_dates.extend(frame["trade_date"].dt.date.tolist())
        replace_bars(engine_, by_key[(row["code"], row["exchange"])]["id"], frame)

    replace_trading_calendar(engine_, generated_dates)

    return {
        "instruments": len(rows),
        "stocks": len(stock_rows),
        "etfs": len(etf_rows),
        "database": settings_database_label(),
    }


def settings_database_label() -> str:
    from .db import database_label

    return database_label()

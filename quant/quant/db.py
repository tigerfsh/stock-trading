from __future__ import annotations

from datetime import date
from pathlib import Path
from typing import Iterable

import pandas as pd
from sqlalchemy import (
    BigInteger,
    Boolean,
    Column,
    Date,
    Float,
    Index,
    Integer,
    MetaData,
    String,
    Table,
    UniqueConstraint,
    create_engine,
    delete,
    insert,
    select,
)
from sqlalchemy.engine import Engine

from .config import ROOT, settings


metadata = MetaData()

instruments = Table(
    "instruments",
    metadata,
    Column("id", Integer, primary_key=True),
    Column("code", String(16), nullable=False),
    Column("exchange", String(16), nullable=False),
    Column("asset_type", String(16), nullable=False),
    Column("name", String(128), nullable=False),
    Column("industry", String(64), nullable=True),
    Column("status", String(16), nullable=False, default="active"),
    Column("market_cap", BigInteger, nullable=False, default=0),
    Column("growth_score", Float, nullable=False, default=0.5),
    Column("quality_score", Float, nullable=False, default=0.5),
    UniqueConstraint("code", "exchange", name="uq_instruments_code_exchange"),
)

trading_calendar = Table(
    "trading_calendar",
    metadata,
    Column("trade_date", Date, primary_key=True),
    Column("is_open", Boolean, nullable=False, default=True),
    Column("exchange", String(16), nullable=False, default="SSE"),
)

daily_bars = Table(
    "daily_bars",
    metadata,
    Column("id", Integer, primary_key=True),
    Column("instrument_id", Integer, nullable=False),
    Column("trade_date", Date, nullable=False),
    Column("open", BigInteger, nullable=False),
    Column("high", BigInteger, nullable=False),
    Column("low", BigInteger, nullable=False),
    Column("close", BigInteger, nullable=False),
    Column("volume", BigInteger, nullable=False),
    Column("amount", BigInteger, nullable=False),
    Column("adj_factor", Float, nullable=False, default=1.0),
    Column("is_suspended", Boolean, nullable=False, default=False),
    UniqueConstraint("instrument_id", "trade_date", name="uq_daily_bar"),
)

Index("ix_daily_bars_instrument_date", daily_bars.c.instrument_id, daily_bars.c.trade_date)
Index("ix_daily_bars_date_instrument", daily_bars.c.trade_date, daily_bars.c.instrument_id)


def engine() -> Engine:
    url = settings().database_url
    if url.startswith("sqlite:///"):
        db_path = Path(url.removeprefix("sqlite:///"))
        db_path.parent.mkdir(parents=True, exist_ok=True)
    return create_engine(url, future=True)


def initialize(engine_: Engine | None = None) -> Engine:
    engine_ = engine_ or engine()
    metadata.create_all(engine_)
    return engine_


def upsert_instruments(engine_: Engine, rows: Iterable[dict]) -> None:
    with engine_.begin() as connection:
        for row in rows:
            existing = connection.execute(
                select(instruments.c.id).where(
                    instruments.c.code == row["code"],
                    instruments.c.exchange == row["exchange"],
                )
            ).scalar_one_or_none()
            if existing is None:
                connection.execute(insert(instruments).values(**row))
            else:
                connection.execute(
                    instruments.update()
                    .where(instruments.c.id == existing)
                    .values(**row)
                )


def replace_bars(engine_: Engine, instrument_id: int, frame: pd.DataFrame) -> None:
    records = []
    for row in frame.itertuples(index=False):
        records.append(
            {
                "instrument_id": instrument_id,
                "trade_date": row.trade_date.date()
                if hasattr(row.trade_date, "date")
                else row.trade_date,
                "open": int(row.open),
                "high": int(row.high),
                "low": int(row.low),
                "close": int(row.close),
                "volume": int(row.volume),
                "amount": int(row.amount),
                "adj_factor": 1.0,
                "is_suspended": False,
            }
        )

    with engine_.begin() as connection:
        connection.execute(
            delete(daily_bars).where(daily_bars.c.instrument_id == instrument_id)
        )
        if records:
            connection.execute(insert(daily_bars), records)


def load_instruments(engine_: Engine, asset_types: list[str] | None = None) -> list[dict]:
    query = select(instruments)
    if asset_types:
        query = query.where(instruments.c.asset_type.in_(asset_types))
    with engine_.connect() as connection:
        return [dict(row._mapping) for row in connection.execute(query)]


def load_bars(
    engine_: Engine,
    instrument_ids: list[int] | None = None,
    start_date: date | None = None,
    end_date: date | None = None,
) -> pd.DataFrame:
    query = select(
        daily_bars.c.instrument_id,
        daily_bars.c.trade_date,
        daily_bars.c.open,
        daily_bars.c.high,
        daily_bars.c.low,
        daily_bars.c.close,
        daily_bars.c.volume,
        daily_bars.c.amount,
        daily_bars.c.is_suspended,
    ).order_by(daily_bars.c.trade_date.asc())
    if instrument_ids:
        query = query.where(daily_bars.c.instrument_id.in_(instrument_ids))
    if start_date:
        query = query.where(daily_bars.c.trade_date >= start_date)
    if end_date:
        query = query.where(daily_bars.c.trade_date <= end_date)

    with engine_.connect() as connection:
        rows = [dict(row._mapping) for row in connection.execute(query)]
    frame = pd.DataFrame(rows)
    if not frame.empty:
        frame["trade_date"] = pd.to_datetime(frame["trade_date"])
    return frame


def replace_trading_calendar(engine_: Engine, dates: Iterable[date], exchange: str = "SSE") -> int:
    records = [
        {"trade_date": trade_date, "is_open": True, "exchange": exchange}
        for trade_date in sorted(set(dates))
    ]
    with engine_.begin() as connection:
        connection.execute(delete(trading_calendar))
        if records:
            connection.execute(insert(trading_calendar), records)
    return len(records)


def load_trading_calendar(
    engine_: Engine,
    start_date: date | None = None,
    end_date: date | None = None,
) -> list[date]:
    query = select(trading_calendar.c.trade_date).where(trading_calendar.c.is_open.is_(True))
    if start_date:
        query = query.where(trading_calendar.c.trade_date >= start_date)
    if end_date:
        query = query.where(trading_calendar.c.trade_date <= end_date)
    query = query.order_by(trading_calendar.c.trade_date.asc())
    with engine_.connect() as connection:
        return [row[0] for row in connection.execute(query)]


def database_exists() -> bool:
    url = settings().database_url
    if url.startswith("sqlite:///"):
        return Path(url.removeprefix("sqlite:///")).exists()
    return True


def database_label() -> str:
    url = settings().database_url
    return "SQLite" if url.startswith("sqlite:///") else "PostgreSQL"


DEFAULT_STORAGE = ROOT / "storage"
DEFAULT_STORAGE.mkdir(parents=True, exist_ok=True)

from pathlib import Path

from quant.backtest import run_backtest
from quant.builtin import dsl_for
from quant.db import engine, initialize
from quant.demo_data import seed_demo
from quant.engine import scan


def test_demo_seed_and_scan(tmp_path: Path, monkeypatch) -> None:
    database = tmp_path / "quant.sqlite3"
    monkeypatch.setenv("QUANT_DATABASE_URL", f"sqlite:///{database}")
    seed_demo()
    result = scan(initialize(engine()), dsl_for("small-bullish"), "all", 20)
    assert result["recommendations"]
    assert result["summary"]["matched"] >= 1
    first = result["recommendations"][0]
    assert first["current_price"] > 0
    assert first["plan_json"]["levels"]
    assert first["stop_loss"] < first["current_price"]


def test_backtest_returns_curve(tmp_path: Path, monkeypatch) -> None:
    database = tmp_path / "quant_backtest.sqlite3"
    monkeypatch.setenv("QUANT_DATABASE_URL", f"sqlite:///{database}")
    seed_demo()
    engine_ = initialize(engine())
    result = run_backtest(
        engine_,
        dsl_for("ascending-channel"),
        start_date=__import__("datetime").date.today() - __import__("datetime").timedelta(days=500),
        end_date=__import__("datetime").date.today(),
        initial_cash=100_000_000,
    )
    assert result["metrics"]["trade_count"] >= 0
    assert result["equity_curve"]
    assert "total_return_pct" in result["metrics"]


def test_market_snapshot_shape(tmp_path: Path, monkeypatch) -> None:
    from quant.market_sync import build_market_snapshot

    database = tmp_path / "quant_snapshot.sqlite3"
    monkeypatch.setenv("QUANT_DATABASE_URL", f"sqlite:///{database}")
    seed_demo()
    payload = build_market_snapshot(initialize(engine()), 20)
    assert payload["instruments"]
    first = payload["instruments"][0]
    assert first["code"]
    assert first["bars"]
    assert len(first["bars"]) <= 20


def test_suspended_instrument_is_excluded_from_scan(tmp_path: Path, monkeypatch) -> None:
    from sqlalchemy import select, update
    from quant.db import daily_bars, instruments

    database = tmp_path / "quant_suspended.sqlite3"
    monkeypatch.setenv("QUANT_DATABASE_URL", f"sqlite:///{database}")
    seed_demo()
    engine_ = initialize(engine())

    with engine_.connect() as connection:
        instrument_id = connection.execute(
            select(instruments.c.id).where(instruments.c.code == "600005")
        ).scalar_one()
        latest = connection.execute(
            select(daily_bars.c.trade_date)
            .where(daily_bars.c.instrument_id == instrument_id)
            .order_by(daily_bars.c.trade_date.desc())
            .limit(1)
        ).scalar_one()
    with engine_.begin() as connection:
        connection.execute(
            update(daily_bars)
            .where(
                daily_bars.c.instrument_id == instrument_id,
                daily_bars.c.trade_date == latest,
            )
            .values(is_suspended=True, volume=0)
        )

    result = scan(engine_, dsl_for("small-bullish"), "all", 20)
    assert all(item["code"] != "600005" for item in result["recommendations"])


def test_trading_calendar_excludes_weekends(tmp_path: Path, monkeypatch) -> None:
    from quant.db import load_trading_calendar

    database = tmp_path / "quant_calendar.sqlite3"
    monkeypatch.setenv("QUANT_DATABASE_URL", f"sqlite:///{database}")
    seed_demo()
    calendar = load_trading_calendar(initialize(engine()))
    assert calendar
    assert all(value.weekday() < 5 for value in calendar)

from __future__ import annotations

from dataclasses import dataclass, field
from datetime import date

import numpy as np
import pandas as pd
from sqlalchemy.engine import Engine

from .db import load_bars, load_instruments, load_trading_calendar
from .strategies import evaluate, rank_candidates, strategy_key


@dataclass
class Position:
    instrument_id: int
    code: str
    name: str
    asset_type: str
    quantity: int
    entry_price: float
    opened_on: pd.Timestamp
    stop_loss: float
    target: float
    entry_date: date


@dataclass
class BacktestState:
    cash: float
    positions: dict[int, Position] = field(default_factory=dict)
    trades: list[dict] = field(default_factory=list)


def _fee(asset_type: str, side: str, amount: float, commission_rate: float, stamp_duty_rate: float) -> float:
    fee = amount * commission_rate
    if side == "sell" and asset_type == "stock":
        fee += amount * stamp_duty_rate
    return fee


def run_backtest(
    engine: Engine,
    dsl: dict,
    start_date: date,
    end_date: date,
    initial_cash: int = 1_000_000_00,
    max_positions: int = 5,
) -> dict:
    instruments = load_instruments(engine, ["stock", "etf"])
    if not instruments:
        raise RuntimeError("本地行情库为空，无法回测。")

    instrument_map = {item["id"]: item for item in instruments}
    bars = load_bars(engine, list(instrument_map), start_date, end_date)
    if bars.empty:
        raise RuntimeError("指定时间范围内没有行情数据。")

    frames = {
        instrument_id: frame.sort_values("trade_date").reset_index(drop=True)
        for instrument_id, frame in bars.groupby("instrument_id")
    }
    calendar_dates = load_trading_calendar(
        engine,
        start_date=start_date,
        end_date=end_date,
    )
    dates = (
        [pd.Timestamp(value) for value in calendar_dates]
        if calendar_dates
        else sorted(bars["trade_date"].dropna().unique())
    )
    if len(dates) < 80:
        raise RuntimeError("回测区间过短，至少需要 80 个交易日。")

    commission_rate = 0.00025
    stamp_duty_rate = 0.0005
    slippage_bps = 5.0
    state = BacktestState(cash=float(initial_cash))
    equity_curve: list[dict] = []
    peak = float(initial_cash)

    for day_index, current_date in enumerate(dates):
        current_ts = pd.Timestamp(current_date)

        # Marks and exits use the current day's bar. A position bought today is not
        # eligible for exit until the next trading day, which enforces T+1.
        for instrument_id in list(state.positions):
            position = state.positions[instrument_id]
            if current_ts <= position.opened_on:
                continue
            frame = frames[instrument_id]
            bar = frame[frame["trade_date"] == current_ts]
            if bar.empty:
                continue
            row = bar.iloc[-1]
            if bool(row.get("is_suspended", False)) or int(row.get("volume", 0)) <= 0:
                continue
            exit_price: float | None = None
            exit_reason = ""
            if float(row["low"]) <= position.stop_loss:
                exit_price = position.stop_loss * (1 - slippage_bps / 10_000)
                exit_reason = "止损"
            elif float(row["high"]) >= position.target:
                exit_price = position.target * (1 - slippage_bps / 10_000)
                exit_reason = "止盈"
            elif (current_ts - position.opened_on).days >= 20:
                exit_price = float(row["close"]) * (1 - slippage_bps / 10_000)
                exit_reason = "时间退出"

            if exit_price is not None:
                amount = exit_price * position.quantity
                fee = _fee(position.asset_type, "sell", amount, commission_rate, stamp_duty_rate)
                state.cash += amount - fee
                state.trades.append(
                    {
                        "code": position.code,
                        "name": position.name,
                        "side": "sell",
                        "date": current_ts.date().isoformat(),
                        "price": round(exit_price, 2),
                        "quantity": position.quantity,
                        "fee": round(fee, 2),
                        "reason": exit_reason,
                    }
                )
                del state.positions[instrument_id]

        # Enter on rebalance days using only information available before today.
        if day_index % 5 == 0 and len(state.positions) < max_positions:
            candidates: list[dict] = []
            for instrument_id, frame in frames.items():
                history = frame[frame["trade_date"] < current_ts]
                if len(history) < 70:
                    continue
                instrument = instrument_map[instrument_id]
                candidates.extend(evaluate(instrument, history, dsl, "all", max_positions * 3))

            ranked = rank_candidates(candidates, max_positions * 2)
            slots = max_positions - len(state.positions)
            for candidate in ranked[:slots]:
                if candidate["code"] in {position.code for position in state.positions.values()}:
                    continue
                instrument_id = next(
                    item["id"]
                    for item in instrument_map.values()
                    if item["code"] == candidate["code"]
                    and item["exchange"] == candidate["exchange"]
                )
                frame = frames[instrument_id]
                bar = frame[frame["trade_date"] == current_ts]
                if bar.empty:
                    continue
                bar_row = bar.iloc[-1]
                if bool(bar_row.get("is_suspended", False)) or int(bar_row.get("volume", 0)) <= 0:
                    continue
                open_price = float(bar_row["open"])
                if open_price <= 0:
                    continue
                equity_before = state.cash + sum(
                    position.quantity * open_price for position in state.positions.values()
                )
                allocation = min(equity_before * 0.18, state.cash * 0.95)
                quantity = int(allocation // open_price // 100) * 100
                if quantity <= 0:
                    continue
                amount = quantity * open_price
                fee = _fee(candidate["asset_type"], "buy", amount, commission_rate, 0)
                if amount + fee > state.cash:
                    continue
                state.cash -= amount + fee
                state.positions[instrument_id] = Position(
                    instrument_id=instrument_id,
                    code=candidate["code"],
                    name=candidate["name"],
                    asset_type=candidate["asset_type"],
                    quantity=quantity,
                    entry_price=open_price,
                    opened_on=current_ts,
                    stop_loss=candidate["stop_loss"] / 100.0,
                    target=candidate["plan_json"]["targets"][0] / 100.0,
                    entry_date=current_ts.date(),
                )
                state.trades.append(
                    {
                        "code": candidate["code"],
                        "name": candidate["name"],
                        "side": "buy",
                        "date": current_ts.date().isoformat(),
                        "price": round(open_price, 2),
                        "quantity": quantity,
                        "fee": round(fee, 2),
                        "reason": candidate["reason_json"]["summary"],
                    }
                )

        market_value = 0.0
        for instrument_id, position in state.positions.items():
            frame = frames[instrument_id]
            bar = frame[frame["trade_date"] <= current_ts]
            if not bar.empty:
                market_value += float(bar.iloc[-1]["close"]) * position.quantity
        equity = state.cash + market_value
        peak = max(peak, equity)
        drawdown = (peak - equity) / peak * 100 if peak else 0.0
        equity_curve.append(
            {
                "date": current_ts.date().isoformat(),
                "equity": round(equity, 2),
                "drawdown_pct": round(drawdown, 4),
                "positions": len(state.positions),
            }
        )

    final_equity = equity_curve[-1]["equity"] if equity_curve else float(initial_cash)
    total_return = final_equity / initial_cash - 1.0
    days = max((pd.Timestamp(end_date) - pd.Timestamp(start_date)).days, 1)
    annualized = (1.0 + total_return) ** (365.0 / days) - 1.0 if total_return > -1 else -1.0
    daily_returns = pd.Series([row["equity"] for row in equity_curve]).pct_change().dropna()
    sharpe = (
        float(daily_returns.mean() / daily_returns.std() * np.sqrt(252))
        if len(daily_returns) > 1 and daily_returns.std() > 0
        else 0.0
    )
    max_drawdown = max((row["drawdown_pct"] for row in equity_curve), default=0.0)
    sells = [trade for trade in state.trades if trade["side"] == "sell"]
    wins = [trade for trade in state.trades if trade["side"] == "sell"]
    win_rate = 0.0

    # Compute realized PnL per instrument using FIFO-lite matching by code.
    realized: dict[str, list[float]] = {}
    buys: dict[str, list[tuple[float, int]]] = {}
    pnls: list[float] = []
    for trade in state.trades:
        code = trade["code"]
        if trade["side"] == "buy":
            buys.setdefault(code, []).append((trade["price"], trade["quantity"]))
        else:
            remaining = trade["quantity"]
            proceeds = trade["price"] * trade["quantity"]
            cost = 0.0
            while remaining > 0 and buys.get(code):
                buy_price, buy_qty = buys[code][0]
                used = min(remaining, buy_qty)
                cost += buy_price * used
                remaining -= used
                if used == buy_qty:
                    buys[code].pop(0)
                else:
                    buys[code][0] = (buy_price, buy_qty - used)
            pnls.append(proceeds - cost)
    if pnls:
        win_rate = sum(1 for value in pnls if value > 0) / len(pnls) * 100

    gross_profit = sum(value for value in pnls if value > 0)
    gross_loss = abs(sum(value for value in pnls if value < 0))
    profit_factor = gross_profit / gross_loss if gross_loss > 0 else None

    return {
        "engine_version": "quant-engine-0.1.0",
        "data_version": f"market-{pd.Timestamp(dates[-1]).date().isoformat()}",
        "metrics": {
            "strategy": strategy_key(dsl),
            "initial_cash": initial_cash,
            "final_equity": round(final_equity, 2),
            "total_return_pct": round(total_return * 100, 2),
            "annualized_return_pct": round(annualized * 100, 2),
            "max_drawdown_pct": round(max_drawdown, 2),
            "sharpe": round(sharpe, 3),
            "win_rate_pct": round(win_rate, 2),
            "profit_factor": round(profit_factor, 3) if profit_factor is not None else None,
            "trade_count": len(state.trades),
            "closed_trade_count": len(pnls),
            "start_date": pd.Timestamp(dates[0]).date().isoformat(),
            "end_date": pd.Timestamp(dates[-1]).date().isoformat(),
        },
        "equity_curve": equity_curve,
        "trades": state.trades,
    }

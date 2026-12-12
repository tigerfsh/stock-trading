from __future__ import annotations


def build_trade_plan(current_price: int, atr: float, stop_price: float, asset_type: str) -> dict:
    current = float(current_price)
    atr_cents = max(float(atr), current * 0.012)
    structural_stop = min(current * 0.94, current - atr_cents * 1.8)
    stop = max(min(stop_price, current * 0.97), structural_stop)
    stop = int(round(max(stop, current * 0.80)))

    entry_low = int(round(current * 0.985))
    entry_high = int(round(current * 1.005))
    add_one = int(round(current * 1.035))
    add_two = int(round(current * 1.070))
    risk = max(current - stop, current * 0.02)
    target_one = int(round(current + risk * 1.8))
    target_two = int(round(current + risk * 3.0))

    levels = [
        {
            "level_type": "buy",
            "price": entry_low,
            "position_pct": 0.15,
            "condition": "回踩观察区间下沿且未跌破止损",
        },
        {
            "level_type": "buy",
            "price": entry_high,
            "position_pct": 0.15,
            "condition": "区间内企稳或放量站上短期均线",
        },
        {
            "level_type": "add",
            "price": add_one,
            "position_pct": 0.20,
            "condition": "浮盈状态突破短期结构高点且成交量确认",
        },
        {
            "level_type": "add",
            "price": add_two,
            "position_pct": 0.20,
            "condition": "趋势延续且未出现放量滞涨",
        },
        {
            "level_type": "reduce",
            "price": target_one,
            "position_pct": 0.30,
            "condition": "达到第一目标位，分批止盈",
        },
        {
            "level_type": "reduce",
            "price": target_two,
            "position_pct": 0.50,
            "condition": "达到第二目标位或出现趋势背离",
        },
        {
            "level_type": "stop",
            "price": stop,
            "position_pct": 0.0,
            "condition": "收盘跌破止损位，计划失效",
        },
    ]

    return {
        "entry_zone": [entry_low, entry_high],
        "stop_loss": stop,
        "targets": [target_one, target_two],
        "risk_reward": round((target_one - current) / max(current - stop, 1), 2),
        "position": {
            "initial_pct": 0.30,
            "max_pct": 0.70,
            "max_additions": 2,
            "asset_type": asset_type,
        },
        "levels": levels,
        "notes": [
            "所有价格仅为系统内研究计划，不代表真实成交。",
            "加仓前必须已有浮盈，并同步上移整体止损。",
            "跌破止损或策略条件失效时退出观察。",
        ],
    }

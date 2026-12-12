from __future__ import annotations

from datetime import date

import pandas as pd


def _require_akshare():
    try:
        import akshare as ak  # type: ignore
    except ImportError as error:
        raise RuntimeError(
            "AkShare 未安装。请执行 `uv sync --extra data` 安装开源数据依赖。"
        ) from error
    return ak


def _exchange_for(code: str) -> str:
    if code.startswith(("6", "5", "9")):
        return "SSE"
    if code.startswith(("4", "8")):
        return "BSE"
    return "SZSE"


def fetch_akshare_universe(asset_type: str = "stock", limit: int | None = None) -> list[dict]:
    ak = _require_akshare()
    rows: list[dict] = []
    if asset_type == "etf":
        frame = ak.fund_etf_spot_em()
        for item in frame.to_dict("records"):
            code = str(item.get("代码", "")).zfill(6)
            if not code or code == "000000":
                continue
            name = str(item.get("名称", code))
            rows.append(
                {
                    "code": code,
                    "exchange": _exchange_for(code),
                    "asset_type": "etf",
                    "name": name,
                    "industry": "ETF",
                    "status": "active",
                    "market_cap": 0,
                    "growth_score": 0.5,
                    "quality_score": 0.5,
                }
            )
    else:
        frame = ak.stock_info_a_code_name()
        for item in frame.to_dict("records"):
            code = str(item.get("code", "")).zfill(6)
            name = str(item.get("name", code))
            if not code or code == "000000":
                continue
            rows.append(
                {
                    "code": code,
                    "exchange": _exchange_for(code),
                    "asset_type": "stock",
                    "name": name,
                    "industry": None,
                    "status": "active",
                    "market_cap": 0,
                    "growth_score": 0.5,
                    "quality_score": 0.5,
                }
            )
    if limit:
        rows = rows[:limit]
    return rows


def fetch_akshare_bars(
    code: str,
    asset_type: str,
    start_date: date,
    end_date: date,
) -> pd.DataFrame:
    ak = _require_akshare()
    start = start_date.strftime("%Y%m%d")
    end = end_date.strftime("%Y%m%d")

    if asset_type == "etf":
        frame = ak.fund_etf_hist_em(
            symbol=code,
            period="daily",
            start_date=start,
            end_date=end,
            adjust="",
        )
    else:
        frame = ak.stock_zh_a_hist(
            symbol=code,
            period="daily",
            start_date=start,
            end_date=end,
            adjust="",
        )

    if frame is None or frame.empty:
        raise RuntimeError(f"AkShare 未返回 {code} 的日线数据")

    frame = frame.rename(
        columns={
            "日期": "trade_date",
            "开盘": "open",
            "最高": "high",
            "最低": "low",
            "收盘": "close",
            "成交量": "volume",
            "成交额": "amount",
        }
    )
    required = ["trade_date", "open", "high", "low", "close", "volume", "amount"]
    missing = [column for column in required if column not in frame.columns]
    if missing:
        raise RuntimeError(f"AkShare 字段缺失: {', '.join(missing)}")

    result = frame[required].copy()
    result["trade_date"] = pd.to_datetime(result["trade_date"])
    for column in ["open", "high", "low", "close", "volume", "amount"]:
        result[column] = pd.to_numeric(result[column], errors="coerce").fillna(0)
    return result


def fetch_akshare_trade_calendar(start_date: date, end_date: date) -> list[date]:
    ak = _require_akshare()
    frame = ak.tool_trade_date_hist_sina()
    if frame is None or frame.empty or "trade_date" not in frame.columns:
        raise RuntimeError("AkShare 未返回交易日历")
    dates = pd.to_datetime(frame["trade_date"]).dt.date
    return [item for item in dates if start_date <= item <= end_date]

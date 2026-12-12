from __future__ import annotations

from datetime import date

import pandas as pd


def _require_baostock():
    try:
        import baostock as bs  # type: ignore
    except ImportError as error:
        raise RuntimeError(
            "Baostock 未安装。请执行 `uv sync --extra data` 安装开源数据依赖。"
        ) from error
    return bs


def _baostock_code(code: str) -> str:
    if code.startswith(("6", "5", "9")):
        return f"sh.{code}"
    return f"sz.{code}"


def fetch_baostock_bars(
    code: str,
    asset_type: str,
    start_date: date,
    end_date: date,
) -> pd.DataFrame:
    bs = _require_baostock()
    login = bs.login()
    if login.error_code != "0":
        raise RuntimeError(f"Baostock 登录失败: {login.error_msg}")
    try:
        query = bs.query_history_k_data_plus(
            _baostock_code(code),
            "date,open,high,low,close,volume,amount",
            start_date=start_date.isoformat(),
            end_date=end_date.isoformat(),
            frequency="d",
            adjustflag="3",
        )
        if query.error_code != "0":
            raise RuntimeError(f"Baostock 查询失败: {query.error_msg}")
        rows = []
        while query.next():
            rows.append(query.get_row_data())
        frame = pd.DataFrame(rows, columns=query.fields)
    finally:
        bs.logout()

    if frame.empty:
        raise RuntimeError(f"Baostock 未返回 {code} 的日线数据")

    frame = frame.rename(columns={"date": "trade_date"})
    frame["trade_date"] = pd.to_datetime(frame["trade_date"])
    for column in ["open", "high", "low", "close", "volume", "amount"]:
        frame[column] = pd.to_numeric(frame[column], errors="coerce").fillna(0)
    return frame[["trade_date", "open", "high", "low", "close", "volume", "amount"]]

"""Open market data provider adapters."""

from .akshare_provider import fetch_akshare_bars, fetch_akshare_trade_calendar, fetch_akshare_universe
from .baostock_provider import fetch_baostock_bars

__all__ = [
    "fetch_akshare_bars",
    "fetch_akshare_trade_calendar",
    "fetch_akshare_universe",
    "fetch_baostock_bars",
]

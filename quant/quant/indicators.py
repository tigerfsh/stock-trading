from __future__ import annotations

from dataclasses import dataclass

import numpy as np
import pandas as pd


@dataclass(frozen=True)
class Snapshot:
    close: float
    ma20: float
    ma60: float
    ma20_slope_pct: float
    distance_ma20_pct: float
    atr: float
    volatility_pct: float
    volume_ratio: float
    amount_20d: float
    return_20d_pct: float
    return_60d_pct: float
    consecutive_up_days: int
    recent_up_days: int
    recent_small_bullish: bool
    channel_slope_pct: float
    channel_r_squared: float
    channel_position: float
    channel_low: float
    channel_high: float


def atr(frame: pd.DataFrame, window: int = 14) -> float:
    high = frame["high"].astype(float)
    low = frame["low"].astype(float)
    close = frame["close"].astype(float)
    previous_close = close.shift(1)
    true_range = pd.concat(
        [
            high - low,
            (high - previous_close).abs(),
            (low - previous_close).abs(),
        ],
        axis=1,
    ).max(axis=1)
    value = true_range.rolling(window).mean().iloc[-1]
    return float(value) if pd.notna(value) else float(true_range.iloc[-1])


def linear_regression(values: np.ndarray) -> tuple[float, float, float, float]:
    """Return slope, intercept, R², residual standard deviation."""
    if len(values) < 3:
        return 0.0, float(values[-1] if len(values) else 0.0), 0.0, 0.0
    x = np.arange(len(values), dtype=float)
    y = values.astype(float)
    slope, intercept = np.polyfit(x, y, 1)
    fitted = slope * x + intercept
    ss_res = float(np.sum((y - fitted) ** 2))
    ss_tot = float(np.sum((y - y.mean()) ** 2))
    r_squared = 1.0 - ss_res / ss_tot if ss_tot > 0 else 0.0
    residual_std = float(np.sqrt(ss_res / max(len(y) - 2, 1)))
    return float(slope), float(intercept), max(0.0, min(1.0, r_squared)), residual_std


def snapshot(frame: pd.DataFrame) -> Snapshot | None:
    if len(frame) < 70:
        return None

    close = frame["close"].astype(float)
    volume = frame["volume"].astype(float)
    amount = frame["amount"].astype(float)
    ma20_series = close.rolling(20).mean()
    ma60_series = close.rolling(60).mean()
    ma20 = float(ma20_series.iloc[-1])
    ma60 = float(ma60_series.iloc[-1])
    last_close = float(close.iloc[-1])

    ma20_earlier = float(ma20_series.iloc[-6])
    ma20_slope_pct = (ma20 / ma20_earlier - 1.0) * 100 if ma20_earlier else 0.0
    distance_ma20_pct = (last_close / ma20 - 1.0) * 100 if ma20 else 0.0
    daily_returns = close.pct_change().dropna()
    volatility_pct = float(daily_returns.tail(20).std() * np.sqrt(252) * 100)
    volume_ratio = float(volume.iloc[-1] / volume.tail(20).mean()) if volume.tail(20).mean() else 0.0
    amount_20d = float(amount.tail(20).mean())
    return_20d_pct = (last_close / float(close.iloc[-21]) - 1.0) * 100 if len(close) > 21 else 0.0
    return_60d_pct = (last_close / float(close.iloc[-61]) - 1.0) * 100 if len(close) > 61 else 0.0

    consecutive_up = 0
    for value in close.diff().iloc[::-1]:
        if value > 0:
            consecutive_up += 1
        else:
            break

    recent = frame.tail(5)
    recent_up_days = int(
        sum(
            1
            for row in recent.itertuples(index=False)
            if row.close > row.open and 0.2 <= (row.close / row.open - 1.0) * 100 <= 3.0
        )
    )
    recent_small_bullish = recent_up_days >= 4

    window = close.tail(60).to_numpy(dtype=float)
    slope, intercept, r_squared, residual_std = linear_regression(window)
    fitted_last = slope * (len(window) - 1) + intercept
    channel_low = float(fitted_last - 2 * residual_std)
    channel_high = float(fitted_last + 2 * residual_std)
    channel_position = (
        (last_close - channel_low) / (channel_high - channel_low)
        if channel_high > channel_low
        else 0.5
    )
    channel_slope_pct = slope / float(window.mean()) * 100 if window.mean() else 0.0

    return Snapshot(
        close=last_close,
        ma20=ma20,
        ma60=ma60,
        ma20_slope_pct=ma20_slope_pct,
        distance_ma20_pct=distance_ma20_pct,
        atr=atr(frame),
        volatility_pct=volatility_pct,
        volume_ratio=volume_ratio,
        amount_20d=amount_20d,
        return_20d_pct=return_20d_pct,
        return_60d_pct=return_60d_pct,
        consecutive_up_days=consecutive_up,
        recent_up_days=recent_up_days,
        recent_small_bullish=recent_small_bullish,
        channel_slope_pct=channel_slope_pct,
        channel_r_squared=r_squared,
        channel_position=float(channel_position),
        channel_low=channel_low,
        channel_high=channel_high,
    )


def normalized(value: float, low: float, high: float) -> float:
    if high <= low:
        return 0.5
    return float(max(0.0, min(1.0, (value - low) / (high - low))))

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{DailyBar, Instrument, User};

pub async fn show(_user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    let instrument = Instrument::find_or_fail(id).await?;
    let bars = DailyBar::query()
        .filter(DailyBar::instrument_id.eq(instrument.id))
        .order_by(DailyBar::trade_date.desc())
        .limit(120)
        .get()
        .await?;

    let mut items: Vec<_> = bars
        .into_iter()
        .map(|bar| {
            json!({
                "trade_date": bar.trade_date,
                "open": bar.open,
                "high": bar.high,
                "low": bar.low,
                "close": bar.close,
                "volume": bar.volume,
                "amount": bar.amount,
            })
        })
        .collect();
    items.reverse();

    Ok(inertia::render(
        "instruments/Show",
        props! {
            instrument => json!({
                "id": instrument.id,
                "code": instrument.code,
                "exchange": instrument.exchange,
                "asset_type": instrument.asset_type,
                "name": instrument.name,
                "industry": instrument.industry,
                "status": instrument.status,
                "latest_price": instrument.latest_price,
                "change_pct": instrument.change_pct,
            }),
            bars => items,
        },
    ))
}

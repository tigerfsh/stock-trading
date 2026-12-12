use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{Holding, Instrument, Portfolio, TradePlan, User};

#[laravel::input(fills = Portfolio)]
#[validate(authenticated)]
pub struct NewPortfolio {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(max_length(1000))]
    #[serde(default)]
    pub description: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewHolding {
    #[validate(required, max_length(16))]
    pub code: String,
    #[validate(required, min_value(1))]
    pub quantity: i64,
    #[validate(required, min_value(0.01))]
    pub average_cost: f64,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let portfolios = Portfolio::query()
        .filter(Portfolio::user_id.eq(user.id))
        .order_by(Portfolio::created_at.desc())
        .get()
        .await?;

    let mut items = Vec::new();
    for portfolio in portfolios {
        let holding_count = Holding::query()
            .filter(Holding::portfolio_id.eq(portfolio.id))
            .count()
            .await?;
        items.push(json!({
            "id": portfolio.id,
            "name": portfolio.name,
            "description": portfolio.description,
            "holding_count": holding_count,
            "created_at": portfolio.created_at,
        }));
    }

    Ok(inertia::render("portfolios/Index", props! { portfolios => items }))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<NewPortfolio>) -> laravel::Result<Redirect> {
    create!(Portfolio {
        user_id: user.id,
        ..form
    })
    .await?;

    inertia::flash("status", "组合创建成功。")?;

    Ok(Redirect::to("/portfolios"))
}

pub async fn show(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    let portfolio = Portfolio::find_or_fail(id).await?;
    laravel::abort_unless(portfolio.user_id == user.id, 404)?;

    let holdings = Holding::query()
        .filter(Holding::portfolio_id.eq(portfolio.id))
        .order_by(Holding::created_at.desc())
        .get()
        .await?;

    let mut items = Vec::new();
    let mut total_cost = 0_i64;
    let mut total_market_value = 0_i64;
    for holding in holdings {
        let instrument = Instrument::find_or_fail(holding.instrument_id).await?;
        let market_value = instrument.latest_price * holding.quantity;
        let cost_value = holding.average_cost * holding.quantity;
        total_cost += cost_value;
        total_market_value += market_value;

        let plan = TradePlan::query()
            .filter(TradePlan::user_id.eq(user.id))
            .filter(TradePlan::instrument_id.eq(instrument.id))
            .order_by(TradePlan::created_at.desc())
            .first()
            .await?;
        let profit_pct = if holding.average_cost > 0 {
            (instrument.latest_price as f64 / holding.average_cost as f64 - 1.0) * 100.0
        } else {
            0.0
        };
        let stop_loss = plan.as_ref().and_then(|plan| plan.stop_loss);
        let (action, action_tone, action_reason) = if let Some(stop) = stop_loss {
            if instrument.latest_price <= stop {
                ("建议止损/清仓", "danger", "最新价格已跌破交易计划止损位。")
            } else if profit_pct >= 20.0 {
                ("考虑分批止盈", "warn", "已有较明显浮盈，可结合目标位分批减仓。")
            } else if profit_pct <= -8.0 {
                ("建议减仓观察", "danger", "亏损扩大且尚未出现明确修复信号。")
            } else if instrument.latest_price <= plan.as_ref().and_then(|plan| plan.entry_low).unwrap_or(stop) {
                ("可观察加仓", "positive", "价格回到计划观察区间，但仍需等待企稳确认。")
            } else {
                ("继续持有观察", "neutral", "尚未触发止损、止盈或加仓条件。")
            }
        } else if profit_pct >= 20.0 {
            ("考虑分批止盈", "warn", "已有明显浮盈，建议关注止盈纪律。")
        } else if profit_pct <= -8.0 {
            ("建议减仓观察", "danger", "亏损扩大，建议重新评估持仓逻辑。")
        } else {
            ("继续持有观察", "neutral", "暂无对应交易计划，建议补充策略跟踪。")
        };

        items.push(json!({
            "id": holding.id,
            "quantity": holding.quantity,
            "available_quantity": holding.available_quantity,
            "average_cost": holding.average_cost,
            "opened_at": holding.opened_at,
            "instrument": {
                "id": instrument.id,
                "code": instrument.code,
                "exchange": instrument.exchange,
                "name": instrument.name,
                "asset_type": instrument.asset_type,
                "latest_price": instrument.latest_price,
                "change_pct": instrument.change_pct,
            },
            "market_value": market_value,
            "cost_value": cost_value,
            "profit": market_value - cost_value,
            "profit_pct": profit_pct,
            "diagnosis": {
                "action": action,
                "tone": action_tone,
                "reason": action_reason,
                "stop_loss": stop_loss,
                "entry_low": plan.as_ref().and_then(|plan| plan.entry_low),
                "entry_high": plan.as_ref().and_then(|plan| plan.entry_high),
            },
        }));
    }

    Ok(inertia::render(
        "portfolios/Show",
        props! {
            portfolio => json!({
                "id": portfolio.id,
                "name": portfolio.name,
                "description": portfolio.description,
                "created_at": portfolio.created_at,
            }),
            holdings => items,
            totalCost => total_cost,
            totalMarketValue => total_market_value,
            totalProfit => total_market_value - total_cost,
        },
    ))
}

pub async fn store_holding(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<NewHolding>,
) -> laravel::Result<Redirect> {
    let portfolio = Portfolio::find_or_fail(id).await?;
    laravel::abort_unless(portfolio.user_id == user.id, 404)?;

    let instrument = Instrument::query()
        .filter(Instrument::code.eq(form.code.trim()))
        .first()
        .await?;

    let Some(instrument) = instrument else {
        invalid!(code => "未找到该标的，请等待行情数据同步后再试。");
    };

    let average_cost = (form.average_cost * 100.0).round() as i64;
    let existing = Holding::query()
        .filter(Holding::portfolio_id.eq(portfolio.id))
        .filter(Holding::instrument_id.eq(instrument.id))
        .first()
        .await?;

    if let Some(mut holding) = existing {
        let new_quantity = holding.quantity + form.quantity;
        let weighted_cost = if new_quantity > 0 {
            ((holding.average_cost * holding.quantity) + (average_cost * form.quantity)) / new_quantity
        } else {
            average_cost
        };
        update!(holding {
            quantity: new_quantity,
            available_quantity: new_quantity,
            average_cost: weighted_cost,
        })
        .await?;
    } else {
        create!(Holding {
            portfolio_id: portfolio.id,
            instrument_id: instrument.id,
            quantity: form.quantity,
            available_quantity: form.quantity,
            average_cost,
        })
        .await?;
    }

    inertia::flash("status", "持仓已更新。")?;

    Ok(Redirect::to(format!("/portfolios/{}", portfolio.id)))
}

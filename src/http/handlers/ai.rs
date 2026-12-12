use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::models::{AiConversation, AiMessage, Strategy, StrategyVersion, User};
use crate::services::{deepseek, jobs};

#[laravel::query]
pub struct AiQuery {
    conversation: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AskAi {
    #[validate(required, max_length(2000))]
    pub prompt: String,
    #[serde(default = "default_mode")]
    pub mode: String,
}

fn default_mode() -> String {
    "explain".to_string()
}

pub async fn index(user: Authenticated<User>, Query(query): Query<AiQuery>) -> laravel::Result<Page> {
    let conversation = match query.conversation {
        Some(id) => {
            let conversation = AiConversation::find(id).await?;
            conversation.filter(|conversation| conversation.user_id == user.id)
        }
        None => {
            AiConversation::query()
                .filter(AiConversation::user_id.eq(user.id))
                .order_by(AiConversation::created_at.desc())
                .first()
                .await?
        }
    };

    let mut messages = Vec::new();
    if let Some(conversation) = &conversation {
        let rows = AiMessage::query()
            .filter(AiMessage::conversation_id.eq(conversation.id))
            .order_by(AiMessage::id.asc())
            .get()
            .await?;
        for message in rows {
            messages.push(json!({
                "id": message.id,
                "role": message.role,
                "content": message.content,
                "created_at": message.created_at,
            }));
        }
    }

    let conversations = AiConversation::query()
        .filter(AiConversation::user_id.eq(user.id))
        .order_by(AiConversation::created_at.desc())
        .limit(20)
        .get()
        .await?;

    Ok(inertia::render(
        "ai/Index",
        props! {
            configured => deepseek::is_configured(),
            conversation => conversation.map(|conversation| json!({
                "id": conversation.id,
                "title": conversation.title,
            })),
            conversations => conversations.into_iter().map(|conversation| json!({
                "id": conversation.id,
                "title": conversation.title,
            })).collect::<Vec<Value>>(),
            messages,
        },
    ))
}

pub async fn ask(user: Authenticated<User>, Valid(form): Valid<AskAi>) -> laravel::Result<Redirect> {
    let title: String = form.prompt.chars().take(32).collect();
    let conversation = create!(AiConversation {
        user_id: user.id,
        conversation_type: "explain",
        title,
        status: "active",
    })
    .await?;

    create!(AiMessage {
        conversation_id: conversation.id,
        role: "user",
        content: &form.prompt,
    })
    .await?;

    if form.mode == "generate_strategy" {
        let system_prompt = "你是量化策略 DSL 生成器。必须只返回一个 JSON 对象，不要返回 Markdown 或解释文字。JSON 格式为 {\"name\":\"策略名称\",\"description\":\"说明\",\"dsl\":{\"schema_version\":\"1.0\",\"strategy\":\"small_bullish|ascending_channel|trend_pullback\",\"params\":{}}}. 只能使用这三种策略类型，不得生成任意代码、SQL 或投资建议。";
        let context = format!(
            "请根据以下需求生成策略草稿。策略只能从碎步小阳(small_bullish)、上升通道(ascending_channel)、趋势回踩(trend_pullback)中选择。需求：{}",
            form.prompt
        );
        let answer = match deepseek::explain(system_prompt, &context).await {
            Ok(answer) => answer,
            Err(_) if !deepseek::is_configured() => {
                invalid!(prompt => "DeepSeek 尚未配置。请在 .env 中设置 DEEPSEEK_API_KEY 后重试。");
            }
            Err(error) => return Err(error),
        };

        let Some(strategy_json) = extract_json(&answer) else {
            invalid!(prompt => "AI 返回的策略格式无效，请重试或换一种描述。");
        };
        let name = strategy_json
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("AI 策略草稿")
            .chars()
            .take(80)
            .collect::<String>();
        let description = strategy_json
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("由 DeepSeek 生成，尚未回测验证。")
            .to_string();
        let dsl = strategy_json.get("dsl").cloned().unwrap_or_else(|| json!({}));
        let strategy_type = dsl.get("strategy").and_then(Value::as_str).unwrap_or("");
        laravel::abort_unless(
            ["small_bullish", "ascending_channel", "trend_pullback"].contains(&strategy_type),
            422,
        )?;
        laravel::abort_unless(dsl.get("schema_version").and_then(Value::as_str) == Some("1.0"), 422)?;

        let slug = format!("ai-{}", jobs::public_id());
        let strategy = create!(Strategy {
            name,
            slug,
            description,
            owner_user_id: Some(user.id),
            asset_scope: "all",
            visibility: "private",
            is_system: false,
        })
        .await?;

        create!(StrategyVersion {
            strategy_id: strategy.id,
            version: 1_i64,
            status: "draft",
            dsl_json: dsl,
            schema_version: "1.0",
            created_by: Some(user.id),
        })
        .await?;

        create!(AiMessage {
            conversation_id: conversation.id,
            role: "assistant",
            content: &answer,
            structured_json: Some(strategy_json),
            model: std::env::var("DEEPSEEK_MODEL").ok(),
            schema_valid: true,
        })
        .await?;

        inertia::flash("status", "AI 策略草稿已生成，请回测验证后再发布。")?;
        return Ok(Redirect::to("/screener"));
    }

    let system_prompt = "你是 A 股策略研究辅助系统。只可基于系统提供的数据和历史回测结果进行分析；不得编造行情、财务数据或收益承诺。回答需包含风险提示，并明确说明不构成投资建议。不要直接执行交易，也不要声称能够预测市场。";
    let context = format!(
        "用户问题：{}\n\n当前系统状态：行情、策略和回测功能处于 V1 实现阶段。若缺少具体标的数据，请明确说明信息不足，不要编造。",
        form.prompt
    );

    let answer = match deepseek::explain(system_prompt, &context).await {
        Ok(answer) => answer,
        Err(_) if !deepseek::is_configured() => {
            invalid!(prompt => "DeepSeek 尚未配置。请在 .env 中设置 DEEPSEEK_API_KEY 后重试。");
        }
        Err(error) => return Err(error),
    };

    create!(AiMessage {
        conversation_id: conversation.id,
        role: "assistant",
        content: &answer,
        model: std::env::var("DEEPSEEK_MODEL").ok(),
        schema_valid: true,
    })
    .await?;

    Ok(Redirect::to(format!("/ai-assistant?conversation={}", conversation.id)))
}

fn extract_json(text: &str) -> Option<Value> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str(&text[start..=end]).ok()
}

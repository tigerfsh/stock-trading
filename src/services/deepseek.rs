use laravel::http::client;
use serde_json::{Value, json};

pub fn is_configured() -> bool {
    std::env::var("DEEPSEEK_API_KEY")
        .map(|key| !key.trim().is_empty())
        .unwrap_or(false)
}

pub async fn explain(system_prompt: &str, user_prompt: &str) -> laravel::Result<String> {
    let api_key = std::env::var("DEEPSEEK_API_KEY")
        .ok()
        .filter(|key| !key.trim().is_empty())
        .ok_or_else(|| laravel::abort_with(503, "DeepSeek 未配置。请设置 DEEPSEEK_API_KEY 后重试。"))?;
    let base_url = std::env::var("DEEPSEEK_BASE_URL").unwrap_or_else(|_| "https://api.deepseek.com".to_string());
    let model = std::env::var("DEEPSEEK_MODEL").unwrap_or_else(|_| "deepseek-chat".to_string());

    let response = client::post(format!("{}/chat/completions", base_url.trim_end_matches('/')))
        .token(&api_key)
        .json(json!({
            "model": model,
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": user_prompt }
            ],
            "temperature": 0.2,
            "max_tokens": 900
        }))
        .await?;

    if !response.successful() {
        return Err(laravel::abort_with(
            502,
            format!("DeepSeek API 返回错误：{}", response.status()),
        ));
    }

    let body: Value = response.json()?;
    body.pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .filter(|content| !content.trim().is_empty())
        .map(str::to_owned)
        .ok_or_else(|| laravel::abort_with(502, "DeepSeek 返回了空响应。"))
}

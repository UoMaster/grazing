use crate::branch;
use crate::model::Provider;
use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::time::Duration;

const SYSTEM_PROMPT: &str = r#"You name Git branches for a multi-project workspace.
The branch name is also a directory name, so it must not contain "/", spaces, dots, underscores, or non-ASCII characters.
Given a description of the work, return exactly three distinct branch names.
Rules:
- use only lowercase ASCII letters, digits, and single hyphens
- 2 to 5 words, at most 48 characters
- start with a short type prefix when it fits: feat-, fix-, refactor-, docs-, test-, chore-, perf-
- describe the concrete change, not generic words like update, changes, or work
- all three must be meaningfully different
- the description may be in any language; always answer in English
Examples: feat-passkey-login, fix-payment-double-charge
Return JSON only in this shape: {"names":["name-one","name-two","name-three"]}"#;

pub struct Client {
    agent: ureq::Agent,
    api_key: String,
    base_url: String,
    model: String,
}

impl Client {
    pub fn new(provider: &Provider) -> Self {
        Client::with_key(&provider.api_key, provider.endpoint()).with_model(&provider.model)
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn models(&self) -> Result<Vec<String>> {
        let url = format!("{}/models", self.base_url);
        let mut response = self
            .agent
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Accept", "application/json")
            .header("User-Agent", user_agent())
            .call()
            .map_err(transport)?;
        let status = response.status().as_u16();
        let body = response
            .body_mut()
            .read_to_string()
            .context("cannot read DeepSeek response")?;
        if !(200..300).contains(&status) {
            return Err(api_error(status, &body));
        }
        let value: Value =
            serde_json::from_str(&body).context("DeepSeek returned invalid JSON for models")?;
        let entries = value
            .get("data")
            .and_then(Value::as_array)
            .context("DeepSeek response has no model list")?;
        let mut models: Vec<String> = entries
            .iter()
            .filter_map(|entry| entry.get("id").and_then(Value::as_str))
            .map(str::to_string)
            .collect();
        models.sort_by(|left, right| {
            model_rank(left)
                .cmp(&model_rank(right))
                .then_with(|| left.cmp(right))
        });
        models.dedup();
        if models.is_empty() {
            bail!("DeepSeek returned no models for this API key");
        }
        Ok(models)
    }

    pub fn suggest(
        &self,
        description: &str,
        projects: &[String],
        avoid: &[String],
    ) -> Result<Vec<String>> {
        let description = description.trim();
        if description.is_empty() {
            bail!("describe the work first");
        }
        if description.chars().count() > 2000 {
            bail!("the work description is too long; keep it under 2000 characters");
        }
        if self.model.trim().is_empty() {
            bail!("no model selected; run `grazing model login`");
        }
        let avoid = normalize_avoid(avoid);
        let mut user = format!("Work description:\n{description}\n\n");
        if !projects.is_empty() {
            user.push_str(&format!("Projects: {}\n", projects.join(", ")));
        }
        if !avoid.is_empty() {
            user.push_str(&format!(
                "Avoid these existing branch names: {}\n",
                avoid.join(", ")
            ));
        }
        user.push_str("\nReturn exactly three names.");
        let body = json!({
            "model": self.model,
            "messages": [
                {"role": "system", "content": SYSTEM_PROMPT},
                {"role": "user", "content": user}
            ],
            "thinking": {"type": "disabled"},
            "response_format": {"type": "json_object"},
            "max_tokens": 200,
            "temperature": 1.2,
            "stream": false
        });
        let url = format!("{}/chat/completions", self.base_url);
        let mut response = self
            .agent
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Accept", "application/json")
            .header("User-Agent", user_agent())
            .send_json(&body)
            .map_err(transport)?;
        let status = response.status().as_u16();
        let text = response
            .body_mut()
            .read_to_string()
            .context("cannot read DeepSeek response")?;
        if !(200..300).contains(&status) {
            return Err(api_error(status, &text));
        }
        let value: Value = serde_json::from_str(&text).context("DeepSeek returned invalid JSON")?;
        let content = value
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .context("DeepSeek response did not include a message")?;
        let names = parse_names(content, &avoid);
        if names.is_empty() {
            bail!("DeepSeek did not return a usable branch name; try again or type one");
        }
        Ok(names)
    }

    pub fn complete(
        &self,
        system: &str,
        user: &str,
        max_tokens: u32,
        temperature: f64,
    ) -> Result<String> {
        if self.model.trim().is_empty() {
            bail!("no model selected; run `grazing model login`");
        }
        let body = json!({
            "model": self.model,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": user}
            ],
            "thinking": {"type": "disabled"},
            "response_format": {"type": "json_object"},
            "max_tokens": max_tokens,
            "temperature": temperature,
            "stream": false
        });
        let url = format!("{}/chat/completions", self.base_url);
        let mut response = self
            .agent
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Accept", "application/json")
            .header("User-Agent", user_agent())
            .send_json(&body)
            .map_err(transport)?;
        let status = response.status().as_u16();
        let text = response
            .body_mut()
            .read_to_string()
            .context("cannot read DeepSeek response")?;
        if !(200..300).contains(&status) {
            return Err(api_error(status, &text));
        }
        let value: Value = serde_json::from_str(&text).context("DeepSeek returned invalid JSON")?;
        value
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .map(str::to_string)
            .context("DeepSeek response did not include a message")
    }

    fn with_key(api_key: &str, base_url: &str) -> Self {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(25)))
            .http_status_as_error(false)
            .build()
            .into();
        Client {
            agent,
            api_key: api_key.to_string(),
            base_url: base_url.trim_end_matches('/').to_string(),
            model: String::new(),
        }
    }

    fn with_model(mut self, model: &str) -> Self {
        self.model = model.to_string();
        self
    }
}

pub fn models(api_key: &str, base_url: &str) -> Result<Vec<String>> {
    Client::with_key(api_key, base_url).models()
}

fn user_agent() -> String {
    format!("grazing/{}", env!("CARGO_PKG_VERSION"))
}

fn transport(error: ureq::Error) -> anyhow::Error {
    match error {
        ureq::Error::Timeout(_) => anyhow!("DeepSeek did not answer in time"),
        other => anyhow!("cannot reach DeepSeek: {other}"),
    }
}

fn api_error(status: u16, body: &str) -> anyhow::Error {
    let message = api_message(body);
    match status {
        401 => anyhow!("DeepSeek rejected the API key; run `grazing model login`"),
        402 => anyhow!("DeepSeek account has insufficient balance"),
        429 => anyhow!("DeepSeek rate limit reached; try again shortly"),
        400..=499 => anyhow!("DeepSeek rejected the request: {message}"),
        500..=599 => anyhow!("DeepSeek is unavailable (HTTP {status}); try again shortly"),
        _ => anyhow!("DeepSeek request failed (HTTP {status}): {message}"),
    }
}

fn api_message(body: &str) -> String {
    let message = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| {
            value
                .pointer("/error/message")
                .and_then(Value::as_str)
                .or_else(|| value.get("message").and_then(Value::as_str))
                .map(str::to_string)
        })
        .unwrap_or_else(|| body.trim().to_string());
    let message = message.split_whitespace().collect::<Vec<_>>().join(" ");
    if message.is_empty() {
        return "no details".to_string();
    }
    message.chars().take(300).collect()
}

fn normalize_avoid(avoid: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for name in avoid {
        let name = name.trim().to_ascii_lowercase();
        if name.is_empty() || !seen.insert(name.clone()) {
            continue;
        }
        result.push(name);
        if result.len() == 60 {
            break;
        }
    }
    result
}

fn parse_names(content: &str, avoid: &[String]) -> Vec<String> {
    let text = strip_fences(content.trim());
    let mut raw = Vec::new();
    if let Ok(value) = serde_json::from_str::<Value>(&text) {
        raw.extend(json_strings(&value));
    }
    if raw.is_empty() {
        raw.extend(
            text.lines()
                .flat_map(|line| line.split([',', ';']))
                .map(str::trim)
                .filter(|line| {
                    !line.is_empty()
                        && !line.contains('{')
                        && !line.contains('}')
                        && !line.contains('[')
                        && !line.contains(']')
                        && !line.contains(':')
                })
                .map(str::to_string),
        );
    }
    let avoid: HashSet<String> = avoid.iter().map(|name| name.to_ascii_lowercase()).collect();
    let mut seen = HashSet::new();
    let mut names = Vec::new();
    for value in raw {
        let Some(name) = branch::sanitize(&value) else {
            continue;
        };
        if avoid.contains(&name) || !seen.insert(name.clone()) {
            continue;
        }
        names.push(name);
        if names.len() == 3 {
            break;
        }
    }
    names
}

fn json_strings(value: &Value) -> Vec<String> {
    if let Some(array) = value.as_array() {
        return array
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect();
    }
    if let Some(text) = value.as_str() {
        return text.split([',', ';', '\n']).map(str::to_string).collect();
    }
    for key in ["names", "branches", "suggestions"] {
        if let Some(array) = value.get(key).and_then(Value::as_array) {
            return array
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect();
        }
        if let Some(text) = value.get(key).and_then(Value::as_str) {
            return text.split([',', ';', '\n']).map(str::to_string).collect();
        }
    }
    Vec::new()
}

fn strip_fences(text: &str) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    if lines
        .first()
        .is_some_and(|line| line.trim_start().starts_with("```"))
    {
        lines.remove(0);
    }
    if lines
        .last()
        .is_some_and(|line| line.trim_start().starts_with("```"))
    {
        lines.pop();
    }
    lines.join("\n")
}

fn model_rank(model: &str) -> u8 {
    match model {
        "deepseek-flash" => 0,
        "deepseek-chat" => 1,
        "deepseek-v4-pro" => 2,
        _ => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::{model_rank, parse_names};

    #[test]
    fn parses_json_names() {
        let names = parse_names(
            r#"{"names":["feat/passkey login","fix-payment","feat-passkey-login"]}"#,
            &[],
        );
        assert_eq!(
            names,
            vec!["feat-passkey-login".to_string(), "fix-payment".to_string()]
        );
    }

    #[test]
    fn parses_fenced_and_plain_output() {
        let fenced = parse_names(
            "```json\n{\"names\":[\"add-search\",\"search-index\",\"feat-search\"]}\n```",
            &[],
        );
        assert_eq!(fenced.len(), 3);
        let plain = parse_names("1. add-search\n2. search-index\n3. feat-search\n", &[]);
        assert_eq!(plain.len(), 3);
        let names = parse_names("add-names\nfix-users\nfeat-branches\n", &[]);
        assert_eq!(
            names,
            vec![
                "add-names".to_string(),
                "fix-users".to_string(),
                "feat-branches".to_string()
            ]
        );
        let names = parse_names("add-names, fix-users; docs-branches", &[]);
        assert_eq!(names.len(), 3);
    }

    #[test]
    fn filters_avoided_and_duplicate_names() {
        let names = parse_names(
            r#"{"names":["main","feat-login","feat-login","fix-login"]}"#,
            &["main".to_string()],
        );
        assert_eq!(
            names,
            vec!["feat-login".to_string(), "fix-login".to_string()]
        );
    }

    #[test]
    fn ranks_fast_models_first() {
        assert!(model_rank("deepseek-flash") < model_rank("deepseek-chat"));
        assert!(model_rank("deepseek-chat") < model_rank("deepseek-v4-pro"));
    }
}

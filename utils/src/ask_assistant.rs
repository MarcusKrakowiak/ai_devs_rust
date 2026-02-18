use reqwest::Client;
use serde_json::json;

pub async fn ask_assistant(
    system_prompt: &str,
    user_message: &str,
    endpoint: &str,
    api_key: &str,
    model: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let url = format!(
        "{}/openai/deployments/{}/chat/completions?api-version=2024-03-01-preview",
        endpoint.trim_end_matches('/'),
        model
    );

    let client = Client::new();

    let request_body = json!({
        "model": model,
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": user_message }
        ],
        "temperature": 0.7
    });

    let response = client
        .post(&url)
        .header("api-key", api_key)
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await?;

    let json_result = response.json::<serde_json::Value>().await;

    match json_result {
        Ok(json) => {
            let reply = json["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("No reply from assistant.")
                .to_string();
            Ok(reply)
        }
        Err(e) => {
            eprintln!("Failed to parse assistant response: {}", e);
            Err(Box::new(e))
        }
    }
}

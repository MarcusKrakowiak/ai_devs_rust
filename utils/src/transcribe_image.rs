use reqwest::Client;
use serde_json::json;
use std::{fs, error::Error};
use base64::{engine::general_purpose, Engine as _};

pub async fn transcribe_image(
    system_prompt: &str,
    file_path: &str,
    endpoint: &str,
    api_key: &str,
    model: &str,
) -> Result<String, Box<dyn Error>> {
    // Encode image to base64
    let image_data = fs::read(file_path)?;
    let base64_image = general_purpose::STANDARD.encode(&image_data);

    // Create the image URL string
    let image_url = format!("data:image/jpeg;base64,{}", base64_image);

    // Prepare the request URL
    let url = format!(
        "{}/openai/deployments/{}/chat/completions?api-version=2025-01-01-preview",
        endpoint.trim_end_matches('/'),
        model
    );

    let client = Client::new();

    let request_body = json!({
        "messages": [
            {
                "role": "user",
                "content": [
                    {
                        "type": "text",
                        "text": &system_prompt
                    },
                    {
                        "type": "image_url",
                        "image_url": {
                            "url": image_url
                        }
                    }
                ]
            }
        ],
        "max_tokens": 500
    });

    let response = client
        .post(&url)
        .header("api-key", api_key)
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await?;

    let json_result = response.json::<serde_json::Value>().await?;

    // Extract assistant reply
    let reply = json_result["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("No transcription received.")
        .to_string();

    Ok(reply)
}

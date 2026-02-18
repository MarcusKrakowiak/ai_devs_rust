use std::{error::Error, fs::File};
use std::io::Read;
use reqwest::Client;
use reqwest::multipart::{Form, Part};

pub async fn transcribe_audio(
    file_path: &str,
    endpoint: &str,
    api_key: &str,
    model: &str,
) -> Result<String, Box<dyn Error>> {

    let url = format!(
        "{}/openai/deployments/{}/audio/transcriptions?api-version=2025-03-01-preview",
        endpoint.trim_end_matches('/'),
        &model
    );

    println!("Transcription URL: {}", url);

    let mut file = File::open(file_path)?;
    let mut audio_bytes = Vec::new();
    file.read_to_end(&mut audio_bytes)?;

    let file_name = std::path::Path::new(file_path)
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("Invalid filename")?;

    let form = Form::new()
        .part("file", Part::bytes(audio_bytes).file_name(file_name.to_string()))
        .text("model", String::from(model));

    let client = Client::new();
    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .multipart(form)
        .send()
        .await?;

    let json: serde_json::Value = response.json().await?;
    let reply = json["text"]
        .as_str()
        .unwrap_or("No reply from assistant.")
        .to_string();

    Ok(reply)
}
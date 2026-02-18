use std::fs;
use std::path::Path;
use std::collections::HashMap;
use regex::Regex;
use reqwest::Client;
use reqwest::header::CONTENT_TYPE;
use std::env;

pub async fn send_flag(output: &str, key: &str, base_url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let re = Regex::new(r"\{\{FLG:([A-Z0-9]{5,28})\}\}")?;
    let Some(caps) = re.captures(output) else {
        println!("No flag found in response body.");
        return Ok(());
    };
    let flag = caps[1].to_string();

    println!("Extracted FLAG: {}", flag);

    let client = Client::new();
    let mut form = HashMap::new();
    form.insert("key", key);
    form.insert("flag", &flag);

    let response = client
        .post(&format!("{}/answer", base_url.trim_end_matches('/')))
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .form(&form)
        .send()
        .await?;

    let status = response.status();
    let body = response.text().await?;

    println!("Response status: {}", status);
    println!("Response body:\n{}", body);

    let current_dir = env::current_dir()?;
    let crate_name = current_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("UNKNOWN")
        .to_string();

    let flags_path = Path::new("../env/flags.json");

    let mut flags: HashMap<String, String> = if flags_path.exists() {
        let contents = fs::read_to_string(flags_path)?;
        serde_json::from_str(&contents).unwrap_or_default()
    } else {
        HashMap::new()
    };

    flags.insert(crate_name.clone(), flag);

    let json = serde_json::to_string_pretty(&flags)?;
    fs::write(flags_path, json)?;

    println!("Flag saved to ../env/flags.json under key '{}'", &crate_name);

    Ok(())
}

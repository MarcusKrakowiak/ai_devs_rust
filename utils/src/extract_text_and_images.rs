use soup::prelude::*;
use reqwest::Client;
use std::fs::File;
use std::io::{Write, BufWriter};
use std::collections::HashSet;
use url::Url;

pub async fn extract_text_and_images(
    page_url: &str,
    output_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    let response = client.get(page_url).send().await?;
    let html = response.text().await?;
    let soup = Soup::new(&html);
    let base_url = Url::parse(page_url)?; // Parse base page URL

    // === TEXT ===
    let mut text_parts = Vec::new();
    for tag in &["p", "span", "div", "h1", "h2", "h3", "li"] {
        for node in soup.tag(*tag).find_all() {
            let text = node.text().trim().to_string();
            if !text.is_empty() {
                text_parts.push(text);
            }
        }
    }

    // === IMAGES (resolve relative to base URL) ===
    let mut image_urls = HashSet::new();
    for img in soup.tag("img").find_all() {
        if let Some(src) = img.get("src") {
            if let Ok(full_url) = base_url.join(&src) {
                image_urls.insert(full_url.to_string());
            }
        }
    }

    // === WRITE TO FILE ===
    let mut file = BufWriter::new(File::create(output_path)?);

    writeln!(file, "== Text ==\n{}\n", text_parts.join("\n\n"))?;
    writeln!(file, "== Image URLs ==")?;
    for url in image_urls {
        writeln!(file, "{}", url)?;
    }

    Ok(())
}

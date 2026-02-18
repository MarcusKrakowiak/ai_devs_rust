use utils::{extract_text_and_images};
// use std::fs;
// use std::path::{Path, PathBuf};
// use std::io::Write;
// use std::fs::File;
// use serde::{Serialize, Deserialize};
// use std::collections::HashMap;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    let url = "https://centrala.ag3nts.org/dane/arxiv-draft.html";

    if let Err(e) = extract_text_and_images(&url, "output.txt").await {
        eprintln!("Error: {}", e);
    } else {
        println!("Saved to output.txt");
    }

    Ok(())
}

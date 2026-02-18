use utils::{env::CONFIG, transcribe_image, transcribe_audio, ask_assistant};
use std::fs;
use std::path::{Path, PathBuf};
use std::io::Write;
use std::fs::File;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug)]
struct CategorizationRequest {
    task: String,
    apikey: String,
    answer: HashMap<String, Vec<String>>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    let dir_path = "../env/s02e04/";
    let assistant_role = "Read the text from the image. Provide transcription as a content.";

    for entry in fs::read_dir(dir_path)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() && path.extension().map(|ext| ext == "png").unwrap_or(false) {
            let path_str = path.to_string_lossy();
            println!("Processing: {}", path_str);

            match transcribe_image(&assistant_role, &path_str, &CONFIG.azure_openai_endpoint, &CONFIG.azure_openai_api_key, &CONFIG.azure_openai_deployment).await {
                Ok(transcription) => {
                    let txt_path = path.with_extension("txt");
                    let mut file = File::create(&txt_path)?;
                    file.write_all(transcription.as_bytes())?;
                    println!("Saved transcription to: {}", txt_path.display());
                }
                Err(e) => {
                    eprintln!("Error processing {}: {}\n", path_str, e);
                }
            }
        }

        if path.is_file() && path.extension().map(|ext| ext == "mp3").unwrap_or(false) {
            let path_str = path.to_string_lossy();
            println!("Processing: {}", path_str);

            match transcribe_audio(&path_str, &CONFIG.azure_speech_endpoint, &CONFIG.azure_speech_api_key, &CONFIG.azure_speech_deployment).await {
                Ok(transcription) => {
                    let txt_path = path.with_extension("txt");
                    let mut file = File::create(&txt_path)?;
                    file.write_all(transcription.as_bytes())?;
                    println!("Saved transcription to: {}", txt_path.display());
                }
                Err(e) => {
                    eprintln!("Error processing {}: {}\n", path_str, e);
                }
            }
        }        
    }
    let assistant_role = "You will receive a single file with its content. Decide if it should be categorized under:\n\
        - `people`: if it is about captured people or any traces of their presence\n\
        - `hardware`: if it is about hardware failure (e.g., devices, machines, sensors, etc.)\n\
        If the file is unrelated, respond with `none`.\n\
        \nRespond with only one of: `people`, `hardware`, or `none`.";

    let mut result_map: HashMap<String, Vec<String>> = HashMap::new();

    for entry in fs::read_dir(dir_path)? {
        let entry = entry?;
        let path: PathBuf = entry.path();

        if path.is_file() && path.extension().map(|ext| ext.to_ascii_lowercase() == "txt").unwrap_or(false) {
            let file_name = path
                .file_name()
                .map(|f| f.to_string_lossy().to_string())
                .unwrap_or_else(|| "unknown.txt".to_string());

            println!("Processing: {}", file_name);

            let contents = fs::read_to_string(&path)?;
            let snippet = contents.chars().take(500).collect::<String>();

            let user_message = format!("Filename: {}\nContent:\n{}", file_name, snippet);

            let category = ask_assistant(
                assistant_role,
                &user_message,
                &CONFIG.azure_openai_endpoint,
                &CONFIG.azure_openai_api_key,
                &CONFIG.azure_openai_deployment,
            ).await?;

            let category = category.trim().to_lowercase();

            match category.as_str() {
                "people" | "hardware" => {
                    result_map
                        .entry(category)
                        .or_insert_with(Vec::new)
                        .push(file_name);
                }
                "none" => println!("Skipping unrelated file: {}", file_name),
                _ => println!("Unknown category `{}` for file `{}`", category, file_name),
            }
        }
    }

    let result = CategorizationRequest {
        task: "kategorie".to_string(),
        apikey: CONFIG.ai_devs_api_key.to_string(),
        answer: result_map,
    };

    let json_path = Path::new(dir_path).join("categorization_result.json");
    fs::write(&json_path, serde_json::to_string_pretty(&result)?)?;

    println!("Saved result to {}", json_path.display());
    Ok(())
}

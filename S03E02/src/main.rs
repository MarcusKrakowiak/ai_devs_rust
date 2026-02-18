use utils::{env::CONFIG};
use std::fs;
use tokio;
// use std::error::Error;

use async_openai::{
    config::{AzureConfig},
    types::{
        ChatCompletionRequestSystemMessageArgs,
        ChatCompletionRequestUserMessageArgs, CreateChatCompletionRequestArgs,
    },
    Client,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir_path = "../env/s03e02";

    for entry in fs::read_dir(dir_path)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            let contents = fs::read_to_string(&path)?;
            println!("--- {} ---\n{}", path.display(), contents);
        }
    }

    let config = AzureConfig::new()
        .with_api_base(CONFIG.azure_openai_endpoint.clone())
        .with_api_version("2024-03-01-preview")
        .with_deployment_id(&CONFIG.azure_openai_deployment.clone())
        .with_api_key(CONFIG.azure_openai_api_key.clone());

    let client = Client::with_config(config);
    let assistant_role = "Need your help.";

    let request = CreateChatCompletionRequestArgs::default()
        .max_tokens(512u32)
        .model(&CONFIG.azure_openai_deployment)
        // .tools("file_searchvalue")
        // .tool_choice(value)
        .messages([
            ChatCompletionRequestSystemMessageArgs::default()
                .content(assistant_role)
                .build()?.into(),
            ChatCompletionRequestUserMessageArgs::default()
                .content("Who won the world series in 2020?")
                .build()?.into(),
        ])
        .build()?;

    let response = client.chat().create(request).await?;

    println!("\nResponse:\n");

    let choice = &response.choices[0];

    match &choice.message.content {
        Some(content) => println!("Response: {}", content),
        None => println!("No response content."),
    }

    Ok(())
}

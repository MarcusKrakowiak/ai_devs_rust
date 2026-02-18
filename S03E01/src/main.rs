use utils::{env::CONFIG};
// use std::fs;
use tokio;
// use std::error::Error;

use async_openai::{
    config::{AzureConfig},
    types::{
        ChatCompletionRequestAssistantMessageArgs, ChatCompletionRequestSystemMessageArgs,
        ChatCompletionRequestUserMessageArgs, CreateChatCompletionRequestArgs,
    },
    Client,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _dir_path = "../env/s03e01/facts";

    // for entry in fs::read_dir(dir_path)? {
    //     let entry = entry?;
    //     let path = entry.path();

    //     if path.is_file() {
    //         let contents = fs::read_to_string(&path)?;
    //         println!("--- {} ---\n{}", path.display(), contents);
    //     }
    // }

    // let config = OpenAIConfig::new()
    //     // .with_api_base(&format!(
    //     //     "{}/openai/deployments/{}",
    //     //     CONFIG.azure_openai_endpoint.trim_end_matches('/'),
    //     //     CONFIG.azure_openai_deployment
    //     // ))
    //     .with_api_key(&CONFIG.azure_openai_api_key)
    //     .url(&format!(
    //         "{}/openai/deployments/{}",
    //         CONFIG.azure_openai_endpoint.trim_end_matches('/'),
    //         CONFIG.azure_openai_deployment
    //     ));
    let config = AzureConfig::new()
        .with_api_base(CONFIG.azure_openai_endpoint.clone())
        .with_api_version("2024-03-01-preview")
        .with_deployment_id(&CONFIG.azure_openai_deployment.clone())
        .with_api_key(CONFIG.azure_openai_api_key.clone());

    let client = Client::with_config(config);

    // Build the request
    let request = CreateChatCompletionRequestArgs::default()
        .max_tokens(512u32)
        .model(&CONFIG.azure_openai_deployment)
        .messages([
            ChatCompletionRequestSystemMessageArgs::default()
                .content("You are a helpful assistant.")
                .build()?.into(),
            ChatCompletionRequestUserMessageArgs::default()
                .content("Who won the world series in 2020?")
                .build()?.into(),
            ChatCompletionRequestAssistantMessageArgs::default()
                .content("The Los Angeles Dodgers won the World Series in 2020.")
                .build()?.into(),
            ChatCompletionRequestUserMessageArgs::default()
                .content("Where was it played?")
                .build()?.into(),
        ])
        .build()?;

    // Send the request to Azure OpenAI
    let response = client.chat().create(request).await?;

    // Print response
    println!("\nResponse:\n");
    // for choice in &response.choices {
    //     println!(
    //         "{}: Role: {}  Content: {:?}",
    //         choice.index,
    //         choice.message.role,
    //         choice.message.content
    //     );
    // }
    for choice in response.choices {
        println!(
            "Response {:?}",
            choice.message.content
        );
    }
    Ok(())
}

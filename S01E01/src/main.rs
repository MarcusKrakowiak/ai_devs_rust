use utils::{env::CONFIG, extract_question_s01e01, ask_assistant, send_flag};
use reqwest::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {    
    let question = extract_question_s01e01(&CONFIG.login_url_xyz).await?;
    println!("Question: {}", question);    

    let assistant_role :&str = "You are a helpful assistant. Question need to be replied with year only with digits.";
    let answer = ask_assistant(
        &assistant_role, 
        &question, 
        &CONFIG.azure_openai_endpoint, 
        &CONFIG.azure_openai_api_key, 
        &CONFIG.azure_openai_deployment
    ).await?;
    println!("Answer: {}", answer);  

    let username = "tester";
    let password = "574e112a";

    let client = Client::new();
    let params = [
        ("username", username),
        ("password", password),
        ("answer", &answer),
    ];    

    let login_response = client
        .post(&CONFIG.login_url_xyz)
        .form(&params)
        .send()
        .await?;

    let login_response_text = login_response.text().await?;
    println!("Login response:\n{}", login_response_text);

    send_flag(
        &login_response_text,
        &CONFIG.flag_url_key,
        &CONFIG.flag_url
    ).await?;

    Ok(())
}
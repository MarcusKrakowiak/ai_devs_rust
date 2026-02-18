use utils::{env::CONFIG, ask_assistant, send_flag};
use reqwest::header::CONTENT_TYPE;
use serde::{Serialize, Deserialize};
use std::fmt;

#[derive(Serialize)]
struct Message {
    text: String,
    #[serde(rename = "msgID")]
    msg_id: u64,
}

#[derive(Deserialize)]
struct QuestionResponse {
    text: String,
    #[serde(rename = "msgID")]
    msg_id: u64,
}

impl Message {
    fn new(text: &str, msg_id: u64) -> Self {
        Message {
            text: text.to_string(),
            msg_id: msg_id,
        }
    }
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Message(text: {}, msgID: {})", self.text, self.msg_id)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {    

    let url = format!(
        "{}/verify", 
        CONFIG.login_url_xyz.trim_end_matches('/'));

    let client = reqwest::Client::new();
    client.get(&url).send().await?.text().await?;

    let msg = Message::new("READY", 0);
    let response = client
        .post(&url)
        .header(CONTENT_TYPE, "application/json")
        .json(&msg)
        .send()
        .await?;

    let response = response.text().await?;
    let question: QuestionResponse = serde_json::from_str(&response)?;
    let question_text = question.text;
    println!("Question: {}", question_text);

    let assistant_role :&str = "You are a robot. You are ready to answer questions. Question can be in different language but your answer must be in English.
        Provide only the answer, without any other text. Do not write what was the question.
        For below questions answer with below information:
        - What is capital of Poland? - Kraków
        - What is the number from the book The Hitchhiker's Guide to the Galaxy? - 69
        - What is the current year? - 1999";

    let answer = ask_assistant(
        &assistant_role, 
        &question_text, 
        &CONFIG.azure_openai_endpoint, 
        &CONFIG.azure_openai_api_key, 
        &CONFIG.azure_openai_deployment
    ).await?;
    println!("Answer: {}", answer);  

    let client = reqwest::Client::new();
    let msg = Message::new(&answer, question.msg_id);

    let response = client
        .post(&url)
        .header(CONTENT_TYPE, "application/json")
        .json(&msg)
        .send()
        .await;

    match response {
        Ok(response) => {
            let response_text = response.text().await.unwrap_or_default();
            println!("Final response: {}", response_text);
            send_flag(
                &response_text,
                &CONFIG.flag_url_key,
                &CONFIG.flag_url
            ).await?;
        }
        Err(e) => eprintln!("Failed to send final response: {}", e),
    }

    Ok(())
}
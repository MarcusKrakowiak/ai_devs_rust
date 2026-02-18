use soup::prelude::*;
use reqwest::Client;

pub async fn extract_question_s01e01(
    url: &str
) -> Result<String, Box<dyn std::error::Error>> {
    let client = Client::new();

    let response = client.get(url).send().await?;
    let html = response.text().await?;
    let soup = Soup::new(&html);

    let question_raw = soup
        .tag("p")
        .attr("id", "human-question")
        .find()
        .map(|p| p.text().replace("Question:", "").trim().to_string());

    match question_raw {
        Some(question) => Ok(question),
        None => Err("Question not found on the page".into()),
    }
}
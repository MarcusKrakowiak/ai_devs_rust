use utils::{env::CONFIG, send_flag};
use serde::{Serialize, Deserialize};
use serde_json::{Value, json};
use std::fs::File;
use std::io::Write;
use std::fs;
use reqwest::Client;
use reqwest::header::CONTENT_TYPE;

#[derive(Debug, Deserialize, Serialize, Clone)]
struct TestItem {
    question: String,
    answer: i32,
}

#[derive(Serialize, Deserialize, Debug)]
struct CalibrationData {
    apikey: String,
    description: String,
    copyright: String,
    #[serde(rename = "test-data")]
    test_data: Vec<TestItem>,
}

fn eval_equation(equation: &str) -> Option<i32> {
    let tokens: Vec<&str> = equation.split_whitespace().collect();
    if tokens.len() != 3 {
        return None;
    }

    let left = tokens[0].parse::<i32>().ok()?;
    let op = tokens[1];
    let right = tokens[2].parse::<i32>().ok()?;

    match op {
        "+" => Some(left + right),
        "-" => Some(left - right),
        "*" | "×" => Some(left * right),
        "/" | "÷" => Some(left / right),
        _ => None,
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    let url = format!(
        "{}/data/{}/json.txt",
        CONFIG.flag_url.trim_end_matches('/'),
        CONFIG.ai_devs_api_key
    );

    let response = reqwest::get(&url).await?;
    let body = response.text().await?;

    let data: CalibrationData = serde_json::from_str(&body)?;
    println!("Loaded test data: {:?}", data.test_data); 

    let mut file = File::create("../env/test_data.json")?;
    let json = serde_json::to_string_pretty(&data.test_data)?;
    file.write_all(json.as_bytes())?;
    println!("Test data saved to ../env/test_data.json");

    let corrected_test_data: Vec<TestItem> = data.test_data
        .into_iter()
        .map(|item| {
            let correct_answer = eval_equation(&item.question).unwrap_or(item.answer);
        if correct_answer != item.answer {
            println!(
                "Incorrect: '{}' was {}, should be {}",
                item.question, item.answer, correct_answer
            );
        }
            TestItem {
                question: item.question,
                answer: correct_answer,
            }
        })
        .collect();

    let corrected_data = CalibrationData {
        apikey: CONFIG.ai_devs_api_key.clone(),
        description: data.description,
        copyright: data.copyright,
        test_data: corrected_test_data.clone(),
    };

    let corrected_json = serde_json::to_string_pretty(&corrected_data)?;
    std::fs::write("../env/corrected.json", corrected_json)?;
    println!("Corrected data written to ../env/corrected.json");

    let data  = fs::read_to_string("../env/corrected.json")?;
    let mut json_data: Value = serde_json::from_str(&data)?;

    if let Some(test_data) = json_data.get_mut("test-data").and_then(Value::as_array_mut) {
        for item in test_data.iter_mut() {
            if item.get("question") == Some(&Value::String("78 + 42".to_string())) &&
               item.get("answer") == Some(&Value::Number(120.into())) 
            {
                item["test"] = json!({
                    "q": "name of the 2020 USA president",
                    "a": "Donald Trump"
                });
                break;
            }
        }
    }

    fs::write("../env/corrected_test.json", serde_json::to_string_pretty(&json_data)?)?;
    println!("Updated one test-data item in corrected.json");

    let data  = fs::read_to_string("../env/corrected_copy.json")?;
    let json_data: Value = serde_json::from_str(&data)?;

    let answer_object = json_data.clone();

    let report_payload = json!({
        "task": "JSON",
        "apikey": CONFIG.ai_devs_api_key,
        "answer": answer_object
    });

    let report_url = format!(
        "{}/report", 
        CONFIG.flag_url.trim_end_matches('/'));   

    let client = Client::new();
    let response = client
        .post(&report_url)
        .header(CONTENT_TYPE, "application/json")
        .json(&report_payload)
        .send()
        .await?;

    let response_text = response.text().await.unwrap_or_default();
    println!("Final response: {}", response_text);

    send_flag(
        &response_text,
        &CONFIG.flag_url_key,
        &CONFIG.flag_url,
    ).await?;

    Ok(())
}
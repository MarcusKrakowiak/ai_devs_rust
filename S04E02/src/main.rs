// use itertools::Itertools;
use reqwest::blocking::Client;
use serde::Serialize;
use std::io::Write;

#[derive(Serialize)]
struct Payload<'a> {
    task: &'a str,
    apikey: &'a str,
    answer: &'a Vec<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let url = "https://c3ntrala.ag3nts.org/report";
    let apikey = "3cd6550f-2923-4130-bcce-7ad69247328b";

    let values: Vec<String> = (1..=10).map(|i| format!("{:02}", i)).collect();
    let client = Client::new();

    let total_combinations = 1 << values.len(); // 2^10 = 1024
    for mask in 1..total_combinations {
        let combination: Vec<String> = values
            .iter()
            .enumerate()
            .filter_map(|(i, val)| {
                if (mask >> i) & 1 == 1 {
                    Some(val.clone())
                } else {
                    None
                }
            })
            .collect();

        let payload = Payload {
            task: "research",
            apikey,
            answer: &combination,
        };

        let response = client
            .post(url)
            .header("Content-Type", "application/json; charset=UTF-8")
            .header("User-Agent", "Mozilla/5.0 (compatible; Rust/reqwest)")
            .json(&payload)
            .send()?;

        let status = response.status();
        let body = response.text()?;

        println!(
            "Sent combination ({} items): {:?}, Status: {}",
            combination.len(),
            combination,
            status
        );
        println!("Response body: {}", body);

        if !body.contains("421") {
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open("output.txt")?;

            writeln!(file, "Combination: {:?}", combination)?;
            writeln!(file, "Response: {}", body)?;
            writeln!(file, "----------------------------------------")?;
        }
    }
    Ok(())
}

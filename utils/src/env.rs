use dotenvy::from_path;
use std::path::Path;
use std::env;
use once_cell::sync::Lazy;

#[derive(Debug)]
pub struct Config {
    pub azure_openai_endpoint: String,
    pub azure_openai_api_key: String,
    pub azure_openai_deployment: String,
    pub azure_speech_endpoint: String,
    pub azure_speech_api_key: String,
    pub azure_speech_deployment: String,
    pub azure_image_endpoint: String,
    pub azure_image_api_key: String,
    pub azure_image_deployment: String,
    pub ai_devs_api_key: String,
    pub centrala_agents: String,
    pub login_url_xyz: String,
    pub flag_url: String,
    pub flag_url_key: String
}

pub static CONFIG: Lazy<Config> = Lazy::new(|| {
    let path = Path::new("../env/.env");
    if let Err(err) = from_path(path) {
        eprintln!("Failed to load .env file: {}", err);
    }

    Config {
        azure_openai_endpoint: env::var("AZURE_OPENAI_ENDPOINT").expect("Missing AZURE_OPENAI_ENDPOINT"),
        azure_openai_api_key: env::var("AZURE_OPENAI_API_KEY").expect("Missing AZURE_OPENAI_API_KEY"),
        azure_openai_deployment: env::var("AZURE_OPENAI_DEPLOYMENT").expect("Missing AZURE_OPENAI_DEPLOYMENT"),
        azure_speech_endpoint: env::var("AZURE_SPEECH_ENDPOINT").expect("Missing AZURE_SPEECH_ENDPOINT"),
        azure_speech_api_key: env::var("AZURE_SPEECH_API_KEY").expect("Missing AZURE_SPEECH_API_KEY"),
        azure_speech_deployment: env::var("AZURE_SPEECH_DEPLOYMENT").expect("Missing AZURE_SPEECH_DEPLOYMENT"),
        azure_image_endpoint: env::var("AZURE_IMAGE_ENDPOINT").expect("Missing AZURE_IMAGE_ENDPOINT"),
        azure_image_api_key: env::var("AZURE_IMAGE_API_KEY").expect("Missing AZURE_IMAGE_API_KEY"),
        azure_image_deployment: env::var("AZURE_IMAGE_DEPLOYMENT").expect("Missing AZURE_IMAGE_DEPLOYMENT"),
        ai_devs_api_key: env::var("AI_DEVS_API_KEY").expect("Missing AI_DEVS_API_KEY"),
        centrala_agents: env::var("CENTRALA_AGENTS").expect("Missing CENTRALA_AGENTS"),
        login_url_xyz: env::var("LOGIN_URL_XYZ").expect("Missing LOGIN_URL_XYZ"),
        flag_url: env::var("FLAG_URL").expect("Missing FLAG_URL"),
        flag_url_key: env::var("FLAG_URL_KEY").expect("Missing FLAG_URL_KEY"),
    }
});

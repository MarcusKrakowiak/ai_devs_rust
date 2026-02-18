pub mod env;

pub mod extract_question_s01e01;
pub use extract_question_s01e01::extract_question_s01e01;

pub mod ask_assistant;
pub use ask_assistant::ask_assistant;

pub mod send_flag;
pub use send_flag::send_flag;

pub mod transcribe_image;
pub use transcribe_image::transcribe_image;

pub mod transcribe_audio;
pub use transcribe_audio::transcribe_audio;

pub mod extract_text_and_images;
pub use extract_text_and_images::extract_text_and_images;


// #[cfg(test)]
// mod tests {
//     use super::env;

//     #[test]
//     fn test_env_loading() {
//         let maybe_value = env::get("AI_DEVS_API_KEY");
//         assert!(maybe_value.is_some());
//     }
// }
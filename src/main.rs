use std::env;
mod client;
use client::GeminiClient;
mod tls_client;
mod response;
mod terminal;
mod url_utils;
mod history_manager;
mod history_entry;
mod session_history;
mod image;
mod capsule;
mod constants;
mod bookmark_manager;

// Obtain the URL passed as command line argument
// Returns None if there are no arguments passed.
fn get_command_line_url_argument() -> Option<String> {
    // Collect all arguments into a vector of strings, skipping the program name.
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        None
    } else {
        Some(args.join(" "))
    }
}

fn main() {
    let url = get_command_line_url_argument().unwrap_or(String::from("geminiprotocol.net"));
    let mut client = GeminiClient::new();
    client.navigate_to(&url);
    client.run();
}

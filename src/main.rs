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

// TODO: 40 errors
// TODO: 50 errors
// TODO: 60 errors
// TODO: 10 input
// TODO: log.txt when launching from /usr
// TODO: Should I be able to connect to the first ones? kennedy.gemi.dev/observatory/known-hosts
// TODO: I feel like this should not have broken lines on links geminiquickst.art
// TODO: Keep scroll on the session history
// TODO: midnight.pub/posts/2700 for example keeps returning "pattern not found"
// TODO: Use a logger library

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

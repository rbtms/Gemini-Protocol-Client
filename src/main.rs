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

// TODO: 60 errors
// TODO: 10 input
// TODO: log.txt when launching from /usr
// TODO: Should I be able to connect to the first ones? kennedy.gemi.dev/observatory/known-hosts
// TODO: I feel like this should not have broken lines on links geminiquickst.art
// TODO: midnight.pub/posts/2700 for example keeps returning "pattern not found"
// TODO: Use a logger library
// TODO: F5
// TODO: del works well, but backspace doesnt delete the previous character in the cursor
// TODO: There are a lot of webpages giving 50 and 51 errors when they shouldn't
// TODO: Cache webpages since they mostly dont change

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

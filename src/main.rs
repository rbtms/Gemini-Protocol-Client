use std::env;
mod client;
use client::GeminiClient;
mod tls_client;
mod certificate_manager;
mod response;
mod terminal;
mod url_utils;
mod history_manager;
mod history_entry;
mod session_history;
mod mimetype;
mod capsule;
mod constants;
mod bookmark_manager;
mod data_directory;

// TODO: Don't generate certificates automatically on status code 60
// TODO: Dont reuse certificates on a path above the one where the 60 request was made
// TODO: Make F5 flush the screen
// TODO: Remove :1965 and :1965/ in the middle of URLs
// TODO: Search
// TODO: Bug. When responding to status code 10, the form input is filled with the URL
// TODO: Bug when inputting utf8 on url bar
// TODO: Sometimes it requires entering backspace two times to go to the previous page

const DEFAULT_URL: &str = "geminiprotocol.net";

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
    let mut client = GeminiClient::new();

    let url = if let Some(url) = get_command_line_url_argument() {
        url
    } else if let Some(url) = client.get_last_history_url() {
        url.to_string()
    } else {
        String::from(DEFAULT_URL)
    };
    client.navigate_to(&url, false);

    client.run();
}

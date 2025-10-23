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

fn main() {
    let url = "geminiprotocol.net";
    let mut client = GeminiClient::new();
    client.navigate_to(url);
    client.run();
}

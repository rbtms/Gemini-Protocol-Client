mod client;
use client::GeminiClient;
mod tls_client;
mod response;
mod terminal;
mod url_utils;
mod history;
mod image;
mod capsule;

fn main() {
    let url = "geminiprotocol.net";
    let mut client = GeminiClient::new();
    client.navigate_to(url);
    client.run();
}

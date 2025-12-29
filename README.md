# Gemini Client

**Gemini Client** is a relatively minimal terminal-based browser for the **Gemini protocol**, a small web protocol that runs over TLS.

## Features

* Rendering Gemini pages with full protocol support
* Scrollable content with page navigation
* Image MIME support
* Bookmarks
* Browser history
* Capsule-based session management
* Clickable links with keyboard gestures
* URL input and form handling
* Authentication through TLS certificates


## Getting Started

1. Install **Rust**
2. Clone the repository
3. **Build and run**:

   ```bash
   cargo run
   ```

## Usage

Run it with a URL to navivate to that capsule or without any to go to the most recent one.


## Notes

The bookmarks, history and TLS certificates are kept in the corresponding local folder according to the XDG Base Directory Specification (for example, on Debian it would be ```$HOME/.local/share/gemini```).



## Contributing

This project is for personal use but contributions are welcome.

## License

MIT License.
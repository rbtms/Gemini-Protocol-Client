pub struct History {
    urls: Vec<String>,
    pos: usize
}

/// A struct to maintain a history of visited URLs.
///
/// This struct is used to allow navigation back through previously visited pages.
/// It stores a vector of URLs and maintains a current position index.
///
/// Parameters:
/// - urls: A vector of strings, each representing a URL visited.
/// - pos: The current index in the urls vector (0-based).
///
/// TODO: Returns previous pages even on the first index
impl History {
    pub fn new() -> Self {
        History { urls: Vec::new(), pos: 0 }
    }

    // Add a new URL to the history
    pub fn add_url(&mut self, url: &str) {
        if self.urls.is_empty() || url != self.urls[self.pos-1] {
            if self.pos < self.urls.len() {
                self.urls[self.pos] = url.to_string();
            } else {
                self.urls.push(url.to_string());
            }

            self.pos += 1;
        }
    }

    /// Moves to the previous URL in the history and returns it.
    ///
    /// If the current position is 0, returns None.
    /// Otherwise, moves back one step and returns the URL at the new position.
    ///
    /// Returns:
    /// - Option<String>: The URL at the previous position, or None if at the start.
    pub fn move_previous(&mut self) -> Option<String> {
        if self.pos == 0 {
            None
        } else if self.pos == 1 {
            Some(self.urls[self.pos-1].clone())
        } else {
            self.pos -= 1;
            Some(self.urls[self.pos-1].clone())
        }
    }
}

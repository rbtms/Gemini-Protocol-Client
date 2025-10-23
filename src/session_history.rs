pub struct SessionHistory {
    pub entries: Vec<String>
}

impl SessionHistory {
    pub fn new() -> Self {
        SessionHistory {
            entries: Vec::new()
        }
    }

    // Add a new URL if it's not the last one added
    pub fn add_url(&mut self, url: &str) {
        if self.entries.is_empty() || url != self.entries.last().unwrap() {
            self.entries.push(url.to_string());
        }
    }

    // Remove last entry and return the previous-to-last
    pub fn move_previous(&mut self) -> Option<&str> {
        // There needs to be at least two entries for it to go back to
        // the previous. Don't remove the first one.
        if self.entries.len() < 2 {
            None
        } else {
            self.entries.pop();
            Some(self.entries.last().unwrap())
        }
    }
}

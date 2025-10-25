use crate::capsule::Capsule;

pub struct SessionHistoryEntry {
    url: String,
    scroll: u16,
    cached_capsule: Capsule
}

impl SessionHistoryEntry {
    pub fn new(url: &str, capsule: &Capsule) -> Self {
        SessionHistoryEntry { url: url.to_string(), scroll: 0, cached_capsule: capsule.clone() }
    }
    pub fn get_url(&self) -> &str { &self.url }
    pub fn get_scroll(&self) -> u16 { self.scroll }
    pub fn set_scroll(&mut self, scroll: u16) { self.scroll = scroll; }
}

pub struct SessionHistory {
    pub entries: Vec<SessionHistoryEntry>
}

impl SessionHistory {
    pub fn new() -> Self {
        SessionHistory {
            entries: Vec::new()
        }
    }

    // Add a new URL if it's not the last one added
    pub fn add_url(&mut self, url: &str, capsule: &Capsule) {
        if self.entries.is_empty() || url != self.entries.last().unwrap().url {
            self.entries.push(SessionHistoryEntry::new(url, capsule));
        }
    }

    // Remove last entry and return the previous-to-last
    pub fn move_previous(&mut self) -> Option<&SessionHistoryEntry> {
        // There needs to be at least two entries for it to go back to
        // the previous. Don't remove the first one.
        if self.entries.len() < 2 {
            None
        } else {
            self.entries.pop();
            Some(self.entries.last().unwrap())
        }
    }

    pub fn get_capsule_cached(&self, url: &str) -> Option<&Capsule> {
        for entry in self.entries.iter() {
            if entry.get_url() == url {
                return Some(&entry.cached_capsule)
            }
        }

        None
    }

    pub fn get_actual_scroll(&self) -> u16 {
        if !self.entries.is_empty() {
            return self.entries.last().unwrap().get_scroll();
        }

        0
    }

    pub fn set_actual_scroll(&mut self, scroll: u16) {
        if !self.entries.is_empty() {
            self.entries.last_mut().unwrap().set_scroll(scroll);
        }
    }
}

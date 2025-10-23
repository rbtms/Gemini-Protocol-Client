use crate::capsule::Capsule;
use crate::constants::*;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::io::{Write};
use crate::history_entry::HistoryEntry;

pub struct History {
    entries: Vec<HistoryEntry>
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
    /// Initialize history from file
    pub fn new() -> Self {
        let entries = Self::read_from_file_or_create(PATH_HISTORY_FILE);
        History { entries }
    }

    /// Load entries from file or create the file if it doesn't exist
    fn read_from_file_or_create(filepath: &str) -> Vec<HistoryEntry> {
        let mut entries = Vec::new();

        if !Path::new(filepath).exists() {
            OpenOptions::new()
                .write(true)
                .create(true)
                .open(filepath)
                .unwrap();
        }

        if let Ok(file) = fs::File::open(filepath) {
            for line in BufReader::new(file).lines().flatten() {
                let parts: Vec<&str> = line.splitn(2, ' ').collect();
                if parts.len() == 2
                    && let Ok(epoch) = parts[0].parse::<i64>() {
                        let url = parts[1];
                        entries.push(HistoryEntry::from_file_entry(epoch, url));
                    }
            }
        }

        entries
    }

    // Add a new URL to the history
    pub fn add_url(&mut self, url: &str) {
        self.entries.retain(|entry| entry.get_url() != url);
        self.entries.push(HistoryEntry::new(url));
        self.save();
    }

    /// Save all entries to the history file
    pub fn save(&self) {
        let mut file = OpenOptions::new()
            .write(true)
            .truncate(true)
            .create(true)
            .open(PATH_HISTORY_FILE)
            .unwrap();

        for entry in &self.entries {
            let epoch = entry.get_time().timestamp();
            writeln!(file, "{} {}", epoch, entry.get_url()).unwrap();
        }
    }

    // /// Moves to the previous URL in the history and returns it.
    // ///
    // /// If the current position is 0, returns None.
    // /// Otherwise, moves back one step and returns the URL at the new position.
    // ///
    // /// Returns:
    // /// - Option<String>: The URL at the previous position, or None if at the start.
    // pub fn move_previous(&mut self) -> Option<String> {
    //     if self.pos == 0 {
    //         None
    //     } else if self.pos == 1 {
    //         Some(self.entries[self.pos-1].url.clone())
    //     } else {
    //         self.pos -= 1;
    //         Some(self.entries[self.pos-1].url.clone())
    //     }
    // }

    /// Create the history capsule from the browser history
    pub fn to_capsule(&self) -> Capsule {
        let mut body = String::from("# History\n\n");
        let mut entries: Vec<(String, String, String)> = Vec::new();

        for entry in &self.entries {
            let time = entry.get_time();
            let day = time.format("%d-%m-%Y").to_string();
            let hm = time.format("%H:%M").to_string();

            // Add protocol to go to the absolute URL if clicked and not
            // to a resource
            let mut url = entry.get_url().to_string();
            if !url.starts_with("capsule:") {
                url = format!("gemini://{}", url);
            }

            entries.push((day, hm, url.to_string()));
        }

        // Sort by date and time (descending)
        entries.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));

        // Group entries by day
        let mut current_day = String::new();
        for (day, _, url) in entries {
            if day != current_day {
                if !current_day.is_empty() {
                    body.push('\n');
                }
                body.push_str(&format!("## {}\n\n", day));
                current_day = day;
            }

            body.push_str(&format!("=> {}\n", url));
        }

        Capsule { url: String::from(URL_CAPSULE_HISTORY), body }
    }
}

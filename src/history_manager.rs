use crate::capsule::Capsule;
use crate::constants::*;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::io::{Write};
use crate::history_entry::HistoryEntry;
use crate::data_directory;

/// A struct to maintain a history of visited URLs.
///
/// Parameters:
/// - entries: A vector of history entries, each representing a URL visited and a timestamp
pub struct History {
    entries: Vec<HistoryEntry>,
    path_history_file: String
}

impl History {
    /// Initialize history from file
    pub fn new() -> Self {
        let path_history_file = data_directory::get_filepath(PATH_HISTORY_FILE).unwrap();
        let entries = Self::read_from_file_or_create(&path_history_file);
        History { entries, path_history_file}
    }

    /// Load entries from file or create the file if it doesn't exist
    fn read_from_file_or_create(filepath: &str) -> Vec<HistoryEntry> {
        let mut entries = Vec::new();

        if !Path::new(filepath).exists() {
            OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(filepath)
                .unwrap();
        }

        if let Ok(file) = fs::File::open(filepath) {
            for line in BufReader::new(file).lines().map_while(Result::ok) {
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

    pub fn get_last_entry(&self) -> Option<&HistoryEntry> {
        self.entries.last()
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
            .open(&self.path_history_file)
            .unwrap();

        for entry in &self.entries {
            let epoch = entry.get_time().timestamp();
            writeln!(file, "{} {}", epoch, entry.get_url()).unwrap();
        }
    }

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

        Capsule::new(&String::from(URL_CAPSULE_HISTORY), &body)
    }
}

use chrono::{Local, TimeZone};

type HistoryEntryTime = chrono::DateTime<chrono::Local>;

pub struct HistoryEntry {
    url: String,
    time: HistoryEntryTime
}

impl HistoryEntry {
    pub fn new(url: &str) -> Self {
        let now: HistoryEntryTime = chrono::Local::now();
        HistoryEntry {
            url: url.to_string(),
            time: now
        }
    }

    pub fn get_url(&self) -> &str { &self.url }
    pub fn get_time(&self) -> &HistoryEntryTime { &self.time }

    pub fn from_file_entry(epoch: i64, url: &str) -> Self {
        let time = Local.timestamp_opt(epoch, 0)
            .single()
            .unwrap();

        HistoryEntry {
            url: url.to_string(),
            time,
        }
    }
}

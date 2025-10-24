use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use crate::constants::*;
use crate::capsule::Capsule;
use crate::data_directory;

pub struct Bookmark {
    pub url: String,
}

pub struct BookmarkManager {
    bookmarks: Vec<Bookmark>,
    path_bookmark_file: String
}

impl BookmarkManager {
    // Load bookmarks from a file
    pub fn new() -> Self {
        let path_bookmark_file = data_directory::get_filepath(PATH_BOOKMARK_FILE).unwrap();
        BookmarkManager {
            bookmarks: BookmarkManager::read_from_file_or_create(&path_bookmark_file),
            path_bookmark_file
        }
    }

    fn read_from_file_or_create(filepath: &str) -> Vec<Bookmark> {
        let mut bookmarks: Vec<Bookmark> = Vec::new();

        // Ensure the file exists. Otherwise, create it
        if !Path::new(filepath).exists() {
            OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(filepath)
                .unwrap();
        }

        let file = fs::File::open(filepath).unwrap();
        for line in BufReader::new(file).lines() {
            let line = line.unwrap();
            if !line.trim().is_empty() {
                bookmarks.push(Bookmark { url: line });
            }
        }

        bookmarks
    }

    pub fn has_bookmark(&self, url: &str) -> bool {
        for bookmark in &self.bookmarks {
            if bookmark.url == url {
                return true
            }
        }

        false
    }

    // Add a new bookmark
    pub fn add_bookmark(&mut self, url: &str) -> io::Result<()> {
        self.bookmarks.push(Bookmark { url: url.to_string() });
        self.save()
    }

    // Remove bookmarks that match
    pub fn remove_bookmark(&mut self, query: &str) -> io::Result<()> {
        self.bookmarks.retain(|b| b.url != query);
        self.save()
    }

    // Save bookmarks back to the file
    fn save(&self) -> io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&self.path_bookmark_file)?;

        for b in &self.bookmarks {
            writeln!(file, "{}", b.url)?;
        }

        Ok(())
    }

    /// Creates the bookmark capsule from the actual bookmarks
    pub fn to_capsule(&self) -> Capsule {
        let mut body = String::from("# Bookmarks\n\n");

        for bookmark in &self.bookmarks {
            let url = if !bookmark.url.starts_with("gemini://") && !bookmark.url.starts_with("capsule://") {
                &format!("gemini://{}", bookmark.url)
            } else {
                &bookmark.url
            };

            body.push_str(&format!("=> {}\n", url))
        }

        Capsule::new(&String::from(URL_CAPSULE_BOOKMARKS), &body)
    }
}

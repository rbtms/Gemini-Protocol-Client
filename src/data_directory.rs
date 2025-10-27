// src/gemini_storage.rs
use directories_next::BaseDirs;
use std::fs::{self};
use std::io::{self};
use std::path::{PathBuf};
use std::path::Path;
use std::fs::{OpenOptions};

use crate::constants::PATH_CERT_DIR;

const DIRECTORY_NAME: &str = "gemini";

pub fn get_or_create_data_directory() -> io::Result<String> {
    // Get the OS data directory (like ~/.local/share)
    let base_dirs = BaseDirs::new().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "Could not determine base directory")
    })?;

    let program_dir = base_dirs.data_dir().join(DIRECTORY_NAME);

    // Ensure the directory exists
    fs::create_dir_all(&program_dir)?;

    let program_dir = program_dir.to_string_lossy().into_owned();
    Ok(program_dir)
}

/// Get the full path of a file inside the data directory
pub fn get_filepath(filename: &str) -> io::Result<String> {
    let dir = get_or_create_data_directory()?;
    let full_path: PathBuf = [dir.as_str(), filename].iter().collect();
    Ok(full_path.to_string_lossy().into_owned())
}

pub fn get_cert_filepath(filename: &str) -> io::Result<String> {
    let cert_path = Path::new(PATH_CERT_DIR).join(filename); // join dir + filename
    get_filepath(&cert_path.to_string_lossy())
}

// Helper that creates a file if it doesnt exist. The filename
// is a full path and expected to be obtained from get_filepath
pub fn create_if_doesnt_exit(filepath: &str) {
    if !Path::new(filepath).exists() {
        OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(filepath)
            .unwrap();
    }
}

pub fn create_dir_if_not_exists(dirpath: &str) -> std::io::Result<()> {
    let path = Path::new(dirpath);
    if !path.exists() {
        fs::create_dir_all(path)?; // Creates all parent directories if needed
    }
    Ok(())
}

use std::io::{Write};
use std::fs::{self, OpenOptions};
use std::collections::HashMap;
use std::io::{BufReader, BufRead};
use native_tls::{Certificate};
use sha2::{Digest, Sha256};
use crate::constants::*;
use crate::data_directory;

pub struct CertificateManager {
    cert_fingerprints: HashMap<String, String>,
    known_hosts_filepath: String
}
impl CertificateManager {
    pub fn new() -> Self {
        let known_hosts_filepath = data_directory::get_filepath(PATH_KNOWN_HOSTS_FILE).unwrap();
        Self {
            cert_fingerprints: CertificateManager::read_from_file_or_create(&known_hosts_filepath),
            known_hosts_filepath
        }
    }

    /// Load entries from file or create the file if it doesn't exist
    fn read_from_file_or_create(filepath: &str) -> HashMap<String, String> {
        let mut map = HashMap::new();

        data_directory::create_if_doesnt_exit(filepath);
        if let Ok(file) = fs::File::open(filepath) {
            for line in BufReader::new(file).lines().map_while(Result::ok) {
                let parts: Vec<&str> = line.splitn(2, ' ').collect();
                if parts.len() == 2 {
                    map.insert(parts[0].to_string(), parts[1].to_string());
                } else {
                    panic!("Invalid format entry: {:?}", parts);
                }
            }
        }

        map
    }

    pub fn add_or_check(&mut self, hostname: &str, certificate: Certificate) -> Result<bool, Box<dyn std::error::Error>> {
        let raw_der_bytes = certificate.to_der()?;
        let fingerprint = Sha256::digest(&raw_der_bytes);
        let fingerprint_hex = hex::encode(fingerprint);

        match self.cert_fingerprints.get(hostname) {
            Some(existing_fingerprint) => {
                if existing_fingerprint == &fingerprint_hex {
                    // Matches the stored one — trusted
                    Ok(true)
                } else {
                    // Exists but doesn't match — not trusted
                    Ok(false)
                }
            }
            None => {
                // New host — store it and trusted
                self.cert_fingerprints
                    .insert(hostname.to_string(), fingerprint_hex);

                self.save()?;

                Ok(true)
            }
        }
    }

    fn save(&self) -> std::io::Result<()>  {
        let mut file = OpenOptions::new()
            .write(true)
            .truncate(true)
            .create(true)
            .open(&self.known_hosts_filepath)
            .unwrap();

        for (hostname, fingerprint) in &self.cert_fingerprints {
            writeln!(file, "{} {}", hostname, fingerprint)?;
        }

        Ok(())
    }
}

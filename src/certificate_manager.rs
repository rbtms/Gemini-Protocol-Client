use std::io::{self, Write};
use std::fs::{self, OpenOptions};
use std::collections::HashMap;
use std::io::{BufReader, BufRead};
use std::path::Path;
use sha2::{Digest, Sha256};
use crate::constants::*;
use crate::data_directory;
use rcgen::{generate_simple_self_signed, CertifiedKey};

pub struct CertificateManager {
    known_hosts: HashMap<String, String>, // hostname, fingerprint
    known_hosts_filepath: String
}
impl CertificateManager {
    pub fn new() -> Self {
        let known_hosts_filepath = data_directory::get_filepath(PATH_KNOWN_HOSTS_FILE).unwrap();
        Self {
            known_hosts: CertificateManager::read_from_file_or_create(&known_hosts_filepath),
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

    pub fn add_or_check_fingerprint(&mut self, hostname: &str, certificate: native_tls::Certificate) -> Result<bool, Box<dyn std::error::Error>> {
        let raw_der_bytes = certificate.to_der()?;
        let fingerprint = Sha256::digest(&raw_der_bytes);
        let fingerprint_hex = hex::encode(fingerprint);

        match self.known_hosts.get(hostname) {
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
                self.known_hosts
                    .insert(hostname.to_string(), fingerprint_hex);

                self.save_known_hosts()?;

                Ok(true)
            }
        }
    }

    fn save_known_hosts(&self) -> std::io::Result<()>  {
        let mut file = OpenOptions::new()
            .write(true)
            .truncate(true)
            .create(true)
            .open(&self.known_hosts_filepath)
            .unwrap();

        for (hostname, fingerprint) in &self.known_hosts {
            writeln!(file, "{} {}", hostname, fingerprint)?;
        }

        Ok(())
    }

    pub fn generate_own_cert_for_host(hostname: &str) -> Result<(), Box<dyn std::error::Error>> {
        let local_subject = String::from("localhost");
        let remote_subject = hostname.to_string();
        let subject_alt_names = vec![local_subject, remote_subject];

        let CertifiedKey { cert, key_pair } = generate_simple_self_signed(subject_alt_names)?;

        // Save the certificate and keys
        let certs_dir = data_directory::get_filepath(PATH_CERT_DIR)?;
        data_directory::create_dir_if_not_exists(&certs_dir)?;
        let cert_filepath = data_directory::get_cert_filepath(&format!("cert_{hostname}.pem"))?;
        let key_filepath = data_directory::get_cert_filepath(&format!("key_{hostname}.pem"))?;
        fs::write(cert_filepath, cert.pem())?;
        fs::write(key_filepath, key_pair.serialize_pem())?;

        Ok(())
    }

    /// Returns the contents of the certificate file for a hostname
    pub fn get_cert_pem(hostname: &str) -> io::Result<Vec<u8>> {
        let cert_path = data_directory::get_cert_filepath(&format!("cert_{hostname}.pem"))?;
        fs::read(cert_path)
    }

    /// Returns the contents of the private key file for a hostname
    pub fn get_key_pem(hostname: &str) -> io::Result<Vec<u8>> {
        let key_path = data_directory::get_cert_filepath(&format!("key_{hostname}.pem"))?;
        fs::read(key_path)
    }

    /// Checks if the certificate file for a given hostname exists
    pub fn cert_exists(hostname: &str) -> bool {
        let cert_path = match data_directory::get_cert_filepath(&format!("cert_{hostname}.pem")) {
            Ok(path) => path,
            Err(_) => return false,
        };
        Path::new(&cert_path).exists()
    }
}

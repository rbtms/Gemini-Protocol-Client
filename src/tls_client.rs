use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::io::{BufReader, BufRead};
use native_tls::{TlsConnector, TlsStream, Identity};
use std::time::Duration;
use std::net::SocketAddr;
use crate::response::Response;
use crate::url_utils;

use crate::certificate_manager::CertificateManager;

type TlsTcpStream = TlsStream<TcpStream>;
const PORT_GEMINI: u32 = 1965;
const TIMEOUT_CONNECTION: Duration = Duration::from_secs(6);
const TIMEOUT_READ_WRITE: Duration = Duration::from_secs(6);
const MAXIMUM_REQUEST_RETRIES: usize = 10;
const ERROR_CONNECTION_NOT_ESTABLISHED: &str = "Connection not established.";

pub struct GeminiTlsStream {
    hostname: String,
    stream: Option<TlsTcpStream>,
    _is_using_certificate: bool
}

impl GeminiTlsStream {
    pub fn new() -> Self {
        Self { hostname: String::new(), stream: None, _is_using_certificate: false }
    }

    /// Resolves a hostname and port into a SocketAddr.
    /// Returns the first resolved address or an error if resolution fails.
    /// If no address is found, returns "Unable to resolve address".
    fn resolve_socket_addr(hostname: &str, port: u32) -> Result<SocketAddr, Box<dyn std::error::Error>> {
        let addr = format!("{}:{}", hostname, port);

        // Resolve the domain to a socket address
        let mut socket_addrs = addr.to_socket_addrs()?;
        socket_addrs
            .next() // Take the first resolved address
            .ok_or_else(|| "Unable to resolve address".into()) // Ensure there’s at least one address resolved
    }

    // Remove port on URLs. Some addresses add it.
    fn remove_port(url: &str) -> String {
        let mut url = url;
        if url.ends_with(":1965/") {
            url = url.strip_suffix(":1965/").unwrap();

        } else if url.ends_with(":1965") {
            url = url.strip_suffix(":1965").unwrap();
        }

        url.to_string()
    }

    /// Creates a TLS-secured TCP stream to a given hostname and port.
    ///
    /// This function establishes a TCP connection to the specified host and port,
    /// then wraps it in a TLS stream using a configured TLS connector.
    ///
    /// Parameters:
    /// - hostname: The domain name or IP address of the server.
    /// - port: The port number to connect to (default is 1965 for Gemini).
    ///
    /// Returns:
    /// - A Result containing a TlsTcpStream, or an error if connection or TLS setup fails.
    fn create_stream(hostname: &str, port: u32, use_certificates: bool) -> Result<TlsTcpStream, Box<dyn std::error::Error>> {
        let socket_addr = GeminiTlsStream::resolve_socket_addr(hostname, port)?;

        // Create TCP connection
        let tcp_stream = TcpStream::connect_timeout(&socket_addr, TIMEOUT_CONNECTION)?;
        tcp_stream.set_read_timeout(Some(TIMEOUT_READ_WRITE))?;
        tcp_stream.set_write_timeout(Some(TIMEOUT_READ_WRITE))?;

        // Create TLS connector
        let connector = if use_certificates {
            if !CertificateManager::cert_exists(hostname) {
                CertificateManager::generate_own_cert_for_host(hostname)?
            }

            let cert_pem = CertificateManager::get_cert_pem(hostname)?;
            let key_pem = CertificateManager::get_key_pem(hostname)?;
            let identity = Identity::from_pkcs8(&cert_pem, &key_pem)?;

            TlsConnector::builder()
                .min_protocol_version(Some(native_tls::Protocol::Tlsv12))
                .identity(identity)
                .danger_accept_invalid_certs(true)
                .build()?
        } else {
            TlsConnector::builder()
                .min_protocol_version(Some(native_tls::Protocol::Tlsv12))
                .danger_accept_invalid_certs(true)
                .build()?
        };

        // Perform TLS handshake and return connector
        let stream = connector.connect(hostname, tcp_stream)?;

        // Save certificate fingerprint
        let mut cert_manager = CertificateManager::new();
        let cert = stream.peer_certificate()?.ok_or("No peer certificate.")?;
        let is_trusted = cert_manager.add_or_check_fingerprint(hostname, cert)?;

        if is_trusted {
            Ok(stream)
        } else {
            Err(format!("Certificate mismatch for host {hostname}").into())
        }
    }

    /// Sends a Gemini HTTP request to the server over a TLS-secured stream.
    ///
    /// The request is formatted as "gemini://{hostname}/\r\n" and sent to the server.
    ///
    /// Parameters:
    /// - stream: A mutable reference to the TLS-secured TCP stream to send the request over.
    /// - hostname: The hostname of the server to request data from.
    ///
    /// Returns:
    /// - A Result indicating success or failure in sending the request.
    fn send_request(&mut self, hostname: &str) -> Result<(), Box<dyn std::error::Error>> {
        let stream = self.stream.as_mut().ok_or(ERROR_CONNECTION_NOT_ESTABLISHED)?;

        // Send Gemini request (must end with \r\n)
        let mut url = hostname.to_string();

        if !url.starts_with("gemini://") {
            url = format!("gemini://{}", url);
        }

        let request = format!("{url}\r\n");
        stream.write_all(request.as_bytes())?;

        Ok(())
    }

    /// Reads and parses the response from the server after a request has been sent.
    ///
    /// The function reads the status line, then the body of the response, and returns
    /// the status code, metadata, and raw body as bytes.
    ///
    /// Parameters:
    /// - stream: A mutable reference to the TLS-secured TCP stream to read from.
    ///
    /// Returns:
    /// - A Result containing a tuple of (status_code, meta, body), or an error if reading fails.
    fn read_response(&mut self) -> Result<(u8, String, Vec<u8>), Box<dyn std::error::Error>> {
        let mut stream = self.stream.as_mut().ok_or(ERROR_CONNECTION_NOT_ESTABLISHED)?;
        let mut reader = BufReader::new(&mut stream);

        // Read the status line (the first line)
        let mut status_line = String::new();
        reader.read_line(&mut status_line)?;
        let status_line = status_line.trim_end(); // remove trailing newline

        // Parse status and meta
        let mut parts = status_line.splitn(2, ' ');
        let status_code: u8 = parts.next().unwrap_or("0").parse().unwrap_or(0);
        let meta = parts.next().unwrap_or("").to_string();

        // Now read the rest of the response body as bytes
        let mut body = Vec::new();
        reader.read_to_end(&mut body)?;

        Ok((status_code, meta, body))
    }

    pub fn connect(&mut self, url: &str, use_certificate: bool) -> Result<(), Box<dyn std::error::Error>> {
        let url = GeminiTlsStream::remove_port(url);
        let hostname = url_utils::get_hostname(&url);

        self.stream = Some(GeminiTlsStream::create_stream(&hostname, PORT_GEMINI, use_certificate)?);
        self.hostname = hostname;
        self._is_using_certificate = use_certificate;

        Ok(())
    }

    pub fn get_page(&mut self, url: &str) -> Result<Response, Box<dyn std::error::Error>> {
        self._get_page(url, 0)
    }

    /// Retrieves a full page response from a given URL using a secure TLS connection.
    ///
    /// This function resolves the hostname, establishes a TLS connection, sends a request,
    /// and reads the response. It returns a Response object containing the result.
    ///
    /// Parameters:
    /// - url: The full URL to fetch (e.g., "gemini://example.com/").
    ///
    /// Returns:
    /// - A Result containing a Response object, or an error if any step fails.
    fn _get_page(&mut self, url: &str, retries: usize) -> Result<Response, Box<dyn std::error::Error>> {
        // Remove port on URLs. Some addresses add it.
        let url = GeminiTlsStream::remove_port(url);

        // Attempt to send request again
        if self.send_request(&url).is_err() {
            return self.retry_get_page(&url, retries+1);
        }

        let ret = self.read_response();
        // Internal connection error
        if ret.is_err() {
            self.retry_get_page(&url, retries+1)
        } else {
            let (status_code, meta, body) = ret?;
            if status_code == 0 {
                self.retry_get_page(&url, retries+1)
            } else {
                Ok(Response::new(&url, status_code, meta, body))
            }
        }
    }

    fn retry_get_page(&mut self, url: &str, retries: usize) -> Result<Response, Box<dyn std::error::Error>> {
        if retries < MAXIMUM_REQUEST_RETRIES {
            self.connect(url, self._is_using_certificate)?;
            self._get_page(url, retries+1)
        } else {
            Err(format!("Failed to send request to {} after {} retries", url, MAXIMUM_REQUEST_RETRIES).into())
        }
    }

    /// Closes the underlying TLS connection.
    pub fn close(&mut self) {
        if let Some(mut s) = self.stream.take() {
            let _ = s.shutdown();
        }
    }

    pub fn is_connected(&self) -> bool {
        self.stream.is_some()
    }

    pub fn get_hostname(&self) -> &str {
        &self.hostname
    }

    pub fn is_using_certificate(&self) -> bool {
        self._is_using_certificate
    }
}

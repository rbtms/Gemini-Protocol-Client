use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::io::{BufReader, BufRead};
use native_tls::{TlsConnector, TlsStream};
use std::time::Duration;
use std::net::SocketAddr;
use crate::response::Response;
use crate::url_utils;

use crate::certificate_manager::CertificateManager;

type TlsTcpStream = TlsStream<TcpStream>;
const PORT_GEMINI: u32 = 1965;
const TIMEOUT_CONNECTION: Duration = Duration::from_secs(6);
const TIMEOUT_READ_WRITE: Duration = Duration::from_secs(6);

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
fn create_stream(hostname: &str, port: u32) -> Result<TlsTcpStream, Box<dyn std::error::Error>> {
    let socket_addr = resolve_socket_addr(hostname, port)?;

    // Create TCP connection
    let tcp_stream = TcpStream::connect_timeout(&socket_addr, TIMEOUT_CONNECTION)?;
    tcp_stream.set_read_timeout(Some(TIMEOUT_READ_WRITE))?;
    tcp_stream.set_write_timeout(Some(TIMEOUT_READ_WRITE))?;

    // Create TLS connector
    let connector = TlsConnector::builder()
        .min_protocol_version(Some(native_tls::Protocol::Tlsv12))
        .danger_accept_invalid_certs(true)
        .build()?;

    // Perform TLS handshake and return connector
    let stream = connector.connect(hostname, tcp_stream)?;

    // Save certificate
    let cert = stream.peer_certificate()?.ok_or("No peer certificate.")?;

    let mut cert_manager = CertificateManager::new();
    let is_trusted = cert_manager.add_or_check(hostname, cert)?;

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
fn send_request(stream: &mut TlsTcpStream, hostname: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Send Gemini request (must end with \r\n)
    let mut url = hostname.to_string();

    if !url.starts_with("gemini://") {
        url = format!("gemini://{}", url);
    }

    let request = format!("{url}\r\n");
    stream.write_all(request.as_bytes()).expect("Failed to send request");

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
fn read_response(stream: &mut TlsTcpStream) -> Result<(u8, String, Vec<u8>), Box<dyn std::error::Error>> {
    let mut reader = BufReader::new(stream);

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
pub fn get_page(url: &str) -> Result<Response, Box<dyn std::error::Error>> {
    let hostname = url_utils::get_hostname(url);

    // Remove port on URLs. Some addresses add it.
    let mut url = url;
    if url.ends_with(":1965/") {
        url = url.strip_suffix(":1965/").unwrap();

    } else if url.ends_with(":1965") {
        url = url.strip_suffix(":1965").unwrap();
    }

    let mut stream = create_stream(&hostname, PORT_GEMINI)?;
    send_request(&mut stream, url)?;

    let (status_code, meta, body) = read_response(&mut stream)?;
    Ok(Response::new(url, status_code, meta, body))
}

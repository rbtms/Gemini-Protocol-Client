/// Extracts the hostname from a URL.
///
/// This function parses a URL and returns the host portion (e.g., "example.com").
///
/// Parameters:
/// - url: A string slice representing the full URL.
///
/// Returns:
/// - A string representing the hostname of the URL.
pub fn get_hostname(url: &str) -> String {
    // Remove protocol prefix if present
    let url_cleaned = url.strip_prefix("gemini://").unwrap_or(url);

    // Hostname ends before the first '/'
    if let Some(pos) = url_cleaned.find('/') {
        url_cleaned[..pos].to_string()
    } else {
        url_cleaned.to_string()
    }
}

/// Extracts the route to a resource path from a URL.
///
/// This function returns the path previous to the resource of a URL (e.g., "/resource").
///
/// Parameters:
/// - url: A string slice representing the full URL.
///
/// Returns:
/// - A string representing the base resource path.
pub fn get_base_resource_url(url: &str) -> String {
    if let Some(pos) = url.rfind('/') {
        url[..pos].to_string()
    } else {
        url.to_string()
    }
}

pub fn get_resource_name(url: &str) -> String {
    if let Some(pos) = url.rfind('/') {
        url[pos + 1..].to_string()
    } else {
        url.to_string()
    }
}


/// Parses a URL and concatenates a partial path to it.
///
/// This function combines a base URL with a partial path, ensuring proper protocol and path formatting.
///
/// Parameters:
/// - url: The base URL (e.g., "gemini://example.com").
/// - partial_url: A partial URL path (e.g., "/path", or "resource").
///
/// Returns:
/// - A string representing the fully formed URL.
pub fn concat_url(url: &str, partial_url: &str) -> String {
    // Remove protocol
    if partial_url.starts_with("gemini://") {
        partial_url.to_string()
    } else if partial_url.starts_with('/') {
        format!("{}{}", get_hostname(url), partial_url)
    } else {
        format!("{}/{}", get_base_resource_url(url), partial_url)
    }
}

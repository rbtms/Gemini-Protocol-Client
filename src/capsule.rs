use crate::response::Response;

/// Abstraction of a gemini capsule containing a page
#[derive(Debug)]
pub struct Capsule {
    url: String,
    body: String
}

impl Capsule {
    pub fn new(url: &str, body: &str) -> Self {
        Capsule { url: url.to_string(), body: body.to_string() }
    }

    pub fn set_url(&mut self, url: &str) {
        self.url = url.to_string();
    }

    pub fn get_url(&self) -> &str {
        &self.url
    }

    pub fn get_body(&self) -> &str {
        &self.body
    }

    // Creates an empty capsule
    pub fn empty() -> Self {
        Capsule { url: String::new(), body: String::new() }
    }

    /// Creates a Capsule from a Response struct.
    ///
    /// This method converts a Response object into a Capsule, converting the raw body bytes into a UTF-8 string.
    ///
    /// Parameters:
    /// - response: A Response struct containing the URL, status, metadata, and body bytes.
    ///
    /// Returns:
    /// - A Capsule struct with the URL and body stringified from the response.
    pub fn from_response(response: &Response) -> Self {
        Capsule {
            url: response.url.clone(),
            body:  String::from_utf8(response.body.clone()).unwrap()
        }
    }

    /// Creates a copy of the Capsule.
    pub fn clone(&self) -> Self {
        Capsule::new(&self.url, &self.body)
    }
}

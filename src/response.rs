const STATUS_CODE_CONNECTION_ERROR: u8 = 100; // Internal connection failure of the program

/// Abstraction of a server response with a URL, status, metadata, and raw body bytes.
///
/// This struct is used to represent a server response in the Gemini protocol.
///
/// Parameters:
/// - url: A string slice representing the URL of the resource.
/// - status: The status code of the response.
/// - meta: A string slice representing the response meta.
/// - body: A slice of bytes representing the response body.
///
/// Returns:
/// - A Response struct with the provided fields.
#[derive(Debug)]
pub struct Response {
    pub url: String,
    pub status_code: u8,
    pub meta: String,
    pub body: Vec<u8>
}

impl Response {
    pub fn new(url: &str, status_code: u8, meta: String, body: Vec<u8>) -> Self {
        /*
            Header format: <STATUS> <META>\r\n
            eg. 20 text/gemini

            Code                            Meaning	Notes
            1x	Input	                    Server wants input (like a prompt)
            2x	Success	                    Body follows
            3x	Redirect	                META = new URL
            4x	Temporary failure	        META = explanation (optional)
            5x	Permanent failure	        META = explanation (optional)
            6x	Client certificate needed	META = reason (optional)
        */
        Response { url: url.to_string(), status_code, meta, body }
    }

    pub fn get_meta(&self) -> &str {
        &self.meta
    }

    // Creates a fake response for internal connection errors
    pub fn connection_error(url: &str, err: &dyn std::error::Error) -> Self {
        let body_str = format!(
            "Error: Could not connect to {url}\n{err}",
            url = url,
            err = err
        );

        Response {
            url: url.to_string(),
            status_code: STATUS_CODE_CONNECTION_ERROR,
            meta: "-".to_string(),
            body: body_str.as_bytes().to_vec(),
        }
    }
}

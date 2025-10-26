#[derive(Debug, Clone)]
pub struct ViewLink {
    url: String,     // Last part of the url to connect to
    code: String,    // Identifier code of the link
    row: u16,        // row where the url text is (assuming scroll 0)
    col_start: u16,  // starting column of the text
    col_end: u16,    // ending column of the text
}

impl ViewLink {
    pub fn new(url: String, row: u16, col_start: u16, col_end: u16, code: &str) -> Self {
        ViewLink {
            url, code: code.to_string(), row, col_start, col_end
        }
    }

    pub fn get_url(&self) -> &str { &self.url }
    pub fn get_row(&self) -> u16 { self.row }

    pub fn get_code(&self) -> &str {
        &self.code
    }

    pub fn includes_col(&self, col: u16) -> bool {
        col >= self.col_start && col <= self.col_end
    }
}

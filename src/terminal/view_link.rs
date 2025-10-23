#[derive(Debug)]
pub struct ViewLink {
    url: String,     // Last part of the url to connect to
    row: u16,        // row where the url text is (assuming scroll 0)
    col_start: u16,  // starting column of the text
    col_end: u16,    // ending column of the text
}

impl ViewLink {
    // TODO: Account for full URLs and non-gemini URLs
    pub fn new(url: String, row: u16, col_start: u16, col_end: u16) -> Self {
        ViewLink {
            url, row, col_start, col_end
        }
    }

    pub fn url(&self) -> &str { &self.url }
    pub fn row(&self) -> u16 { self.row }
    pub fn includes_col(&self, col: u16) -> bool { col >= self.col_start && col <= self.col_end }
}

use crate::constants::*;

#[derive(Clone)]
pub enum ParsedElement {
    Normal(String),
    Header1(String),
    Header2(String),
    Header3(String),
    Preformatted(String),
    LinkStart(String, String), // Url, Description start
    LinkDescContinuation(String), // Second part of a splitted description
    ListElementStart(String),
    ListElementContinuation(String), // Second part of a splitted list element
    QuoteStart(String),
    QuoteContinuation(String) // Second part of a splitted quote
}

type LinkType = (String, u16, u16, u16);

pub struct CapsuleBodyParser {
    body: String,
    screen_width: u16,
    elements: Vec<ParsedElement>,
    links: Vec<LinkType>,
    total_lines: u16
}

impl CapsuleBodyParser {
    pub fn new(body: &str, screen_width: u16) -> Self {
        Self { body: body.to_string(), screen_width, elements: Vec::new(), links: Vec::new(), total_lines: 0 }
    }

    pub fn get_elements(&self) -> &Vec<ParsedElement> {
        &self.elements
    }

    pub fn get_links(&self) -> &Vec<LinkType> {
        &self.links
    }

    pub fn get_total_lines(&self) -> u16 {
        self.total_lines
    }

    fn split_line_into_parts(line: &str) -> Vec<String> {
        let mut words_splitted: Vec<String> = Vec::new();
        let mut word = String::new();
        let mut is_space = line.chars().next().is_none_or(|c| c.is_whitespace());

        for c in line.chars() {
            if c.is_whitespace() == is_space {
                // Keep adding characters to the current word
                word.push(c);
            } else {
                // We encountered a space/non-space transition
                if !word.is_empty() {
                    words_splitted.push(word);
                    word = String::new(); // Start a new word
                }
                // Start a new word with the current character
                word.push(c);
                is_space = c.is_whitespace();
            }
        }

        // Add the last word if it's not empty
        if !word.is_empty() {
            words_splitted.push(word);
        }

        words_splitted
    }

    fn wrap_line(&self, line: &str) -> Vec<String> {
        let available_width = self.screen_width.saturating_sub(VIEW_PADDING_LEFT + VIEW_PADDING_RIGHT) as usize;
        if available_width == 0 {
            return vec![];//return vec![line.to_string()];
        }

        let line_splitted = CapsuleBodyParser::split_line_into_parts(line);
        let mut current_line = if let Some(first_word) = line_splitted.first() {
            first_word.clone()
        } else {
            String::new()
        };

        let mut wrapped_lines = Vec::new();
        for word in line_splitted.iter().skip(1) {
            if current_line.chars().count() + word.chars().count() <= available_width {
                current_line.push_str(word);
            } else if !current_line.chars().all(|c| c.is_whitespace()) {
                wrapped_lines.push(current_line.trim_start().to_string());
                current_line = word.to_string();
            } else {
                current_line = word.to_string();
            }
        }

        // Dont add it if it's remaining whitespace
        if !current_line.is_empty() && !current_line.chars().all(|c| c.is_whitespace()) {
            wrapped_lines.push(current_line.trim_start().to_string());
        }

        wrapped_lines
    }

    fn push_splitted_header_line(&mut self, line: &str) -> u16 {
        let mut rows = 0;
        let mut line = line;

        let header_type =
            if line.starts_with("### ") { ParsedElement::Header3 }
                else if line.starts_with("## ") { ParsedElement::Header2 }
                else if line.starts_with("# ") { ParsedElement::Header1 }
                else { panic!("Invalid header: {}", line) };

        // Remove markup
        while line.starts_with('#') {
            line = &line[1..];
        }

        let wrapped_lines = self.wrap_line(line.trim_start());

        for line in wrapped_lines {
            self.elements.push(header_type(line.trim_start().to_string()));
            rows += 1;
        }

        rows
    }

    fn push_link(&mut self, line: &str, current_row: u16) -> u16 {
        // Split parts of the link
        let rest = line[2..].trim();
        let mut parts = rest.splitn(2, char::is_whitespace);
        let url = parts.next().unwrap_or("").to_string();
        let desc = parts.next().unwrap_or("").trim().to_string();
        let mut rows = 1;

        // Push link
        if !url.starts_with("http") {
            let url_len = url.len() as u16;
            self.links.push((
                url.to_string(),
                current_row, // row
                VIEW_PADDING_LEFT, // col_start
                VIEW_PADDING_RIGHT + url_len // col_end
            ));
        }

        // Add the description along the link if there is one
        if !desc.is_empty() {
            let desc_lines = self.wrap_line(&format!("{}{}", " ".repeat(url.len()+4), desc));
            self.elements.push(ParsedElement::LinkStart(url, desc_lines[0].trim_start().to_string()));

            // Push the rest of the lines of the description
            for _line in desc_lines[1..].iter() {
                self.elements.push(ParsedElement::LinkDescContinuation(_line.clone()));
                rows += 1;
            }
        // Otherwise push only the URL
        } else {
            self.elements.push(ParsedElement::LinkStart(url, String::new()));
        }

        rows
    }

    pub fn parse_lines(&mut self) {
        let mut current_row: u16 = VIEW_PADDING_TOP;
        let mut is_preformatted_block = false;
        let mut preformatted_lines: Vec<String> = Vec::new();
        let mut preformatted_block_width: u16 = 0;

        for raw_line in self.body.clone().lines() {
            let line = raw_line;

            // Wait until tag close
            if is_preformatted_block && !line.starts_with("```") {
                let wrapped_lines = self.wrap_line(line);
                for wrapped_line in wrapped_lines {
                    // Keep the block width of the longest line
                    let mut line_length_in_chars = wrapped_line.chars().count() as u16;
                    // Workaround for a Line bug that makes styled Lines not render unicode characters
                    // correctly (and calculating length correctly). In this case we add more space.
                    // The text will show slightly incorrectly, but at least it will show all of it.
                    // TODO: Set a limit to screen_width
                    if !wrapped_line.is_ascii() {
                        line_length_in_chars += line_length_in_chars/2; // 50% more
                    }

                    if preformatted_block_width <  line_length_in_chars {
                        preformatted_block_width = line_length_in_chars;
                    }

                    preformatted_lines.push(wrapped_line.clone());
                    current_row += 1;
                }

                continue;
            }

            // Replace headers
            if line.starts_with("# ") | line.starts_with("## ") | line.starts_with("### ") {
                current_row += self.push_splitted_header_line(line);
            // Replace links
            } else if line.starts_with("=>") {
                current_row += self.push_link(line, current_row);
            // Preformatted block
            } else if line.starts_with("```"){
                is_preformatted_block = !is_preformatted_block;

                // Closing tag
                if !is_preformatted_block {
                    for raw_line in &preformatted_lines {
                        // Append the space of the longest line in the block
                        let line = format!("{}{}", raw_line, " ".repeat(preformatted_block_width as usize - raw_line.chars().count()));
                        self.elements.push(ParsedElement::Preformatted(line.to_string()));
                    }
                }

                // Add padding on the start and end
                self.elements.push(ParsedElement::Normal(String::new()));

                current_row += 1;
            // List
            } else if line.starts_with("* ") {
                // Remove *
                let wrapped_lines = self.wrap_line(line.strip_prefix("* ").unwrap().trim_start());

                self.elements.push(ParsedElement::ListElementStart(wrapped_lines[0].to_string()));
                current_row += 1;

                for wrapped_line in wrapped_lines[1..].iter() {
                    self.elements.push(ParsedElement::ListElementContinuation(wrapped_line.to_string()));
                    current_row += 1;
                }
            // Quote lines
            } else if line.starts_with(">") {
                // Remove >
                let wrapped_lines = self.wrap_line(line.strip_prefix('>').unwrap().trim_start());

                self.elements.push(ParsedElement::QuoteStart(wrapped_lines[0].to_string()));
                current_row += 1;

                for wrapped_line in wrapped_lines[1..].iter() {
                    self.elements.push(ParsedElement::QuoteContinuation(wrapped_line.to_string()));
                    current_row += 1;
                }
            // Leave spacing
            } else if line.is_empty() {
                self.elements.push(ParsedElement::Normal(String::new()));
                current_row += 1;
            } else {
                let wrapped_lines = self.wrap_line(line);

                for wrapped_line in wrapped_lines {
                    self.elements.push(ParsedElement::Normal(wrapped_line.to_string()));
                    current_row += 1;
                }
            }
        }

        self.total_lines = current_row;
    }
}

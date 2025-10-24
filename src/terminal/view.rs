use ratatui::{
    prelude::*, style::Style, text::{Span, Text}, widgets::{Block, Padding, Paragraph, Wrap}
};
use crate::terminal::view_link::ViewLink;

const PADDING_LEFT: u16 = 10;
const PADDING_RIGHT: u16 = 10;
const PADDING_TOP: u16 = 2;
const PADDING_BOTTOM: u16 = 0;
const SCROLL_LINES: u16 = 3; // Number of line skipped by scrolling
const SCROLL_PAGE_SIZE: u16 = 20; // Number of lines skipped when skipping pages

const COLOR_H1: Color           = Color::Green;
const COLOR_H2: Color           = Color::Yellow;
const COLOR_H3: Color           = Color::Red;
const COLOR_LINKS: Color        = Color::Blue;
const COLOR_FG_ALT_TEXT: Color  = Color::Black;
const COLOR_BG_ALT_TEXT: Color  = Color::White;
const COLOR_QUOTES:Color        = Color::Magenta;

pub struct View {
    links: Vec<ViewLink>,
    scroll: u16,
    total_lines: u16
}

impl View {
    pub fn new() -> Self {
        View {
            links: Vec::new(),
            scroll: 0,
            total_lines: 0
        }
    }

    // total_lines getter
    pub fn get_total_lines(&self) -> u16 { self.total_lines }

    // scroll setter
    pub fn set_scroll(&mut self, scroll: u16) {
        self.scroll = scroll;
    }

    // Scroll up one page
    pub fn scroll_pageup(&mut self) {
        // TODO: Pass screen height instead
        if self.scroll + SCROLL_PAGE_SIZE < self.total_lines {
            self.scroll += SCROLL_PAGE_SIZE;
        }
    }

    // Scroll down one page
    pub fn scroll_pagedown(&mut self) {
        if self.scroll > (SCROLL_PAGE_SIZE-1) {
            self.scroll -= SCROLL_PAGE_SIZE;
        } else {
            self.scroll = 0;
        }
    }

    // Scroll up
    pub fn scroll_up(&mut self) {
        self.scroll += SCROLL_LINES;
    }

    // Scroll down
    pub fn scroll_down(&mut self) {
        if self.scroll > (SCROLL_LINES-1) {
            self.scroll -= SCROLL_LINES;
        }
    }

    // Empty the links vector
    pub fn empty_links(&mut self) { self.links = Vec::new(); }
    // Add a link to the links vector
    pub fn add_link(&mut self, link: ViewLink) { self.links.push(link); }

    // Check if there is a link at a given screen coordinate
    pub fn get_link_from_coord(&self, row: u16, col: u16) -> Option<String> {
        for link in &self.links {
            if link.row() >= self.scroll && link.row() - self.scroll == row && link.includes_col(col) {
                return Some(link.url().to_string());
            }
        }

        None
    }

    /// Wraps a line of text to fit within the available screen width, preserving leading spaces.
    ///
    /// # Arguments
    /// - line: The input text to wrap.
    /// - screen_width: The total width of the screen in characters.
    ///
    /// # Returns
    /// - A vector of strings, each representing a line of wrapped text.
    fn wrap_line(line: &str, screen_width: u16) -> Vec<String> {
        let available_width = screen_width.saturating_sub(PADDING_LEFT + PADDING_RIGHT) as usize;
        if available_width == 0 {
            return vec![];//return vec![line.to_string()];
        }

        let mut wrapped_lines = Vec::new();

        // Keep leading spaces
        let leading_spaces = line.chars().take_while(|c| c.is_whitespace()).count();
        let mut current_line = " ".repeat(leading_spaces);

        for word in line.split_whitespace() {
            if current_line.is_empty() {
                current_line.push_str(word);
            } else if current_line.chars().count() + 1 + word.chars().count() <= available_width {
                current_line.push(' '); // TODO: Keep the number of middle whitespaces
                current_line.push_str(word);
            } else {
                wrapped_lines.push(current_line);
                current_line = word.to_string();
            }
        }

        if !current_line.is_empty() {
            wrapped_lines.push(current_line);
        }

        wrapped_lines
    }

    /// Parses a header line (starting with # or ##) and returns a styled Line<'static>.
    ///
    /// # Arguments
    /// - line: The raw header line (e.g., "# Header" or "## Subheader").
    /// - color: The Color enum to apply to the header text.
    ///
    /// Returns a Line<'static> with the header styled appropriately.
    fn parse_header(line: &str, color: Color) -> Line<'static> {
        let line = line.trim_start_matches('#');
        Line::from(Span::styled(
        line[1..].to_string(),
        Style::default()
            .fg(color)
            .add_modifier(Modifier::BOLD),
        ))
    }

    /// Parses a Gemini-style link line and returns wrapped lines and the URL.
    ///
    /// # Arguments
    /// - line: The raw line containing the link (e.g., "=> example.com").
    /// - screen_width: The total width of the screen in characters.
    ///
    /// # Returns a tuple of:
    /// - A vector of Line<'static> representing the formatted output.
    /// - The extracted URL as a String.
    ///
    /// # Note:
    /// Gemini links have the following format:
    /// => <LINK> <OPTIONAL DESCRIPTION>
    ///
    fn parse_gemini_link(line: String, screen_width: u16) -> (Vec<Line<'static>>, String) {
        let mut lines = Vec::new();
        let mut spans = Vec::new();

        // Split parts of the link
        let rest = line[2..].trim();
        let mut parts = rest.splitn(2, char::is_whitespace);
        let url = parts.next().unwrap_or("").to_string();
        let desc = parts.next().unwrap_or("").trim().to_string();

        // Stylize the link
        spans.push(Span::styled(
            url.clone(),
            Style::default().fg(COLOR_LINKS),
        ));

        // Add the description along the link if there is one
        if !desc.is_empty() {
            let desc_lines = View::wrap_line(&format!("{}{}", " ".repeat(url.len()+4), desc), screen_width);

            // Push the URL and the first line of the description
            spans.push(Span::raw("  ".to_string()));
            spans.push(Span::raw(desc_lines[0].trim_start().to_string()));
            lines.push(Line::from(spans));

            // Push the rest of the lines of the description
            for _line in desc_lines[1..].iter() {
                lines.push(Line::raw(_line.clone()));
            }
        // Otherwise push only the URL
        } else {
            lines.push(Line::from(spans));
        }

        (lines, url)
    }

    // Parses a line in a preformatted block
    fn parse_peformatted_line(line_content: String, block_width: u16) -> Line<'static> {
        Line::styled(
        format!("{}{}", line_content, " ".repeat(block_width as usize - line_content.len() + 2)),
        Style::default().fg(COLOR_FG_ALT_TEXT).bg(COLOR_BG_ALT_TEXT)
        )
    }

    fn push_styled_lines_to(line: &str, lines_buf: &mut Vec<Line>, screen_width: u16, style_func: Box<dyn Fn(&str) -> Line<'static>>) -> u16 {
        let mut rows = 0;

        let wrapped_lines = View::wrap_line(line, screen_width);

        for _line in wrapped_lines {
            lines_buf.push(style_func(&_line));
            rows += 1;
        }

        rows
    }

    /// Constructs a `Paragraph` widget and collects link data from the markup content.
    ///
    /// # Arguments
    /// - content: The text to parse.
    /// - screen_width: The width of the terminal screen in characters.
    ///
    /// # Returns a tuple of
    /// - A Paragraph<'static> widget for rendering.
    /// - A vector of tuples containing (url, row, col_start, col_end) for clickable links.
    pub fn build(&mut self, content: &str, screen_width: u16) -> (Paragraph<'static>, Vec<(String, u16, u16, u16)>) {
        let mut lines = Vec::new();
        let mut link_data: Vec<(String, u16, u16, u16)> = Vec::new();
        let mut current_row: u16 = PADDING_TOP;
        let mut is_alt_text = false;
        let mut peformatted_lines: Vec<String> = Vec::new();
        let mut preformatted_block_width: u16 = 0;

        for raw_line in content.lines() {
            let line = raw_line;

            // Wait until tag close
            if is_alt_text && !line.starts_with("```") {
                let wrapped_lines = View::wrap_line(line, screen_width);
                for wrapped_line in wrapped_lines {
                    // Keep the block width of the longest line
                    if preformatted_block_width < wrapped_line.len() as u16 {
                        preformatted_block_width = wrapped_line.len() as u16;
                    }

                    peformatted_lines.push(wrapped_line.clone());
                    current_row += 1;
                }

                continue;
            }

            // Replace #
            if line.starts_with("# ") {
                current_row += View::push_styled_lines_to(line, &mut lines, screen_width,
                    Box::new(|l: &str| View::parse_header(l, COLOR_H1)));
            // Replace ##
            } else if line.starts_with("## ") {
                current_row += View::push_styled_lines_to(line, &mut lines, screen_width,
                    Box::new(|l: &str| View::parse_header(l, COLOR_H2)));
            // Replace ###
            } else if line.starts_with("### ") {
                current_row += View::push_styled_lines_to(line, &mut lines, screen_width,
                    Box::new(|l: &str| View::parse_header(l, COLOR_H3)));
            // Replace links
            } else if line.starts_with("=>") {
                let (wrapped_lines, url) = View::parse_gemini_link(line.to_string(), screen_width);

                if !url.starts_with("http") {
                    let url_len = url.len() as u16;
                    link_data.push((
                        url,
                        current_row, // row
                        PADDING_LEFT, // col_start
                        PADDING_RIGHT + url_len // col_end
                    ));
                }

                for _line in wrapped_lines {
                    lines.push(_line);
                    current_row += 1;
                }
            // Preformatted block
            } else if line.starts_with("```"){
                is_alt_text = !is_alt_text;

                // Closing tag
                if !is_alt_text {
                    for raw_line in &peformatted_lines {
                        lines.push(View::parse_peformatted_line(raw_line.to_string(), preformatted_block_width));
                    }

                    current_row += 1;
                }
            // List
            } else if line.starts_with("* ") {
                let line = line.replacen("*", "•", 1);

                current_row += View::push_styled_lines_to(&line, &mut lines, screen_width,
                    Box::new(|l: &str| Line::raw(l.to_string())));
            // Quote lines
            } else if line.starts_with(">") {
                current_row += View::push_styled_lines_to(line, &mut lines, screen_width,
                    Box::new(|l: &str| Line::styled(l.to_string(), Style::default().fg(COLOR_QUOTES))));
            // Leave spacing
            } else if line.is_empty() {
                lines.push(Line::raw("".to_string()));
                current_row += 1;
            } else {
                current_row += View::push_styled_lines_to(line, &mut lines, screen_width,
                    Box::new(|l: &str| Line::raw(l.to_string())));
            }
        }

        let paragraph = Paragraph::new(Text::from(lines))
            .block(
                Block::default()
                    .padding(Padding::new(PADDING_LEFT, PADDING_RIGHT, PADDING_TOP, PADDING_BOTTOM))
            )
            .wrap(Wrap { trim: false })
            .scroll((self.scroll, 0));

        self.total_lines = current_row;

        (paragraph, link_data)
    }
}

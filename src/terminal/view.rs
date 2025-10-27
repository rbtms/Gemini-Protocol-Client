use ratatui::{
    prelude::*,
    style::Style,
    text::{Span, Text},
    widgets::{Block, Padding, Paragraph, Wrap}
};
use crate::{constants::*, terminal::capsule_body_parser::{CapsuleBodyParser, ParsedLine}};
use crate::terminal::view_link::ViewLink;

const SCROLL_LINES: u16 = 3; // Number of line skipped by scrolling
const SCROLL_PAGE_SIZE: u16 = 20; // Number of lines skipped when skipping pages

const COLOR_H1: Color = Color::Green;
const COLOR_H2: Color = Color::Yellow;
const COLOR_H3: Color = Color::Red;
const COLOR_LINKS: Color = Color::Blue;
const COLOR_FG_PREFORMATTED_BLOCK: Color = Color::Black;
const COLOR_BG_PREFORMATTED_BLOCK: Color = Color::White;
const COLOR_QUOTES:Color = Color::Magenta;

pub struct View {
    links: Vec<ViewLink>,
    is_display_link_codes: bool,
    link_code_buf: String,
    scroll: u16,
    total_lines: u16
}

impl View {
    pub fn new() -> Self {
        View {
            links: Vec::new(),
            is_display_link_codes: false,
            link_code_buf: String::new(),
            scroll: 0,
            total_lines: 0
        }
    }

    pub fn push_link_code_char(&mut self, c: char) {
        self.link_code_buf.push(c);
    }

    // Returns a matching link if there is any
    pub fn get_code_link(&self) -> Option<&ViewLink> {
        self.links.iter()
            .find(|&link| link.get_code() == self.link_code_buf)
            .map(|v| v as _)
    }

    pub fn is_current_code_too_long(&self) -> bool {
        let mut code_length = 0;
        for link in &self.links {
            code_length = link.get_code().len().max(code_length);
        }

        code_length <= self.link_code_buf.len()
    }

    pub fn is_current_code_valid(&self) -> bool {
        let mut is_valid = false;

        for link in &self.links {
            if link.get_code().starts_with(&self.link_code_buf) {
                is_valid = true;
            }
        }

        is_valid
    }

    pub fn set_link_code_display(&mut self, val: bool) {
        // Reset the buffer
        if val == false {
            self.link_code_buf = String::new();
        }

        self.is_display_link_codes = val;
    }

    pub fn set_scroll(&mut self, scroll: u16) {
        self.scroll = scroll;
    }

    // Scroll up one page
    pub fn scroll_pagedown(&mut self) -> u16 {
        if self.scroll + SCROLL_PAGE_SIZE < self.total_lines {
            self.scroll += SCROLL_PAGE_SIZE;
        }
        self.scroll
    }

    // Scroll down one page
    pub fn scroll_pageup(&mut self) -> u16 {
        if self.scroll > (SCROLL_PAGE_SIZE-1) {
            self.scroll -= SCROLL_PAGE_SIZE;
        } else {
            self.scroll = 0;
        }
        self.scroll
    }

    // Scroll up
    pub fn scroll_up(&mut self) -> u16 {
        self.scroll += SCROLL_LINES;
        self.scroll
    }

    // Scroll down
    pub fn scroll_down(&mut self) -> u16 {
        if self.scroll > (SCROLL_LINES-1) {
            self.scroll -= SCROLL_LINES;
        }
        self.scroll
    }

    pub fn scroll_start(&mut self) -> u16 {
        self.scroll = 0;
        0
    }

    pub fn scroll_end(&mut self) -> u16 {
        self.scroll = self.total_lines - 20;
        self.scroll
    }

    // Empty the links vector
    pub fn empty_links(&mut self) { self.links = Vec::new(); }
    // Add a link to the links vector
    pub fn add_link(&mut self, link: ViewLink) { self.links.push(link); }

    // Check if there is a link at a given screen coordinate
    pub fn get_link_from_coord(&self, row: u16, col: u16) -> Option<String> {
        for link in &self.links {
            if link.get_row() >= self.scroll && link.get_row() - self.scroll == row && link.includes_col(col) {
                return Some(link.get_url().to_string());
            }
        }

        None
    }

    fn create_bold_line(line: &str, color: Color) -> Line<'static> {
        Line::from(Span::styled(
        line.to_string(),
        Style::default()
            .fg(color)
            .add_modifier(Modifier::BOLD),
        ))
    }

    // Parses a line in a preformatted block
    fn create_peformatted_line(line: &str) -> Line<'static> {
        Line::styled(
        line.to_string(),
        Style::default().fg(COLOR_FG_PREFORMATTED_BLOCK).bg(COLOR_BG_PREFORMATTED_BLOCK)
        )
    }

    fn create_link_start(url: &str, desc: &str, code_buf: &str) -> Line<'static> {
        let format_f = |s: &str, color| Span::styled(s.to_string(), Style::default().fg(color));

        let mut formatted_url = if url.starts_with('[') {
            let (code, _url) = url.split_once(' ').unwrap();

            let code = code.split_ascii_whitespace().rev().next_back().unwrap();
            let code = code.strip_prefix('[').unwrap().strip_suffix(']').unwrap();

            let mut formatted_url = vec![format_f("[", COLOR_LINKS)];
            formatted_url.push(format_f(&code[..code_buf.len()], Color::Black));
            formatted_url.push(format_f(&code[code_buf.len()..], COLOR_LINKS));
            formatted_url.push(format_f("]", COLOR_LINKS));
            formatted_url.push(format_f(&format!(" {_url}"), COLOR_LINKS));
            formatted_url
        } else {
            vec![format_f(url, COLOR_LINKS)]
        };

        formatted_url.push(Span::raw("  ".to_string()));
        formatted_url.push(Span::raw(desc.trim_start().to_string()));

        Line::from(formatted_url)
    }

    pub fn create_quote(line: &str) -> Line<'static> {
        Line::from(Span::styled(
        line.to_string(),
        Style::default()
            .fg(COLOR_QUOTES)
            .add_modifier(Modifier::ITALIC)
        ))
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
    pub fn build(&mut self, content: &str, screen_width: u16, actual_url: &str) -> (Paragraph<'static>, Vec<ViewLink>) {
        let mut lines: Vec<Line> = Vec::new();

        let mut parser = CapsuleBodyParser::new(content, screen_width, self.is_display_link_codes, actual_url);
        parser.parse_lines();
        self.total_lines = parser.get_total_lines();

        for element in parser.get_elements() {
            match element {
                ParsedLine::Normal(line) =>  lines.push(Line::raw(line.to_string())),
                ParsedLine::Header1(line) => lines.push(View::create_bold_line(line, COLOR_H1)),
                ParsedLine::Header2(line) => lines.push(View::create_bold_line(line, COLOR_H2)),
                ParsedLine::Header3(line) => lines.push(View::create_bold_line(line, COLOR_H3)),
                ParsedLine::Preformatted(line) => lines.push(View::create_peformatted_line(line)),
                ParsedLine::LinkStart(url, desc) => lines.push(View::create_link_start(url, desc, &self.link_code_buf)),
                ParsedLine::LinkDescContinuation(line) => lines.push(Line::raw(line.to_string())),
                ParsedLine::ListElementStart(line) => {
                    let line = format!("• {}", line);
                    lines.push(Line::raw(line.to_string()));
                },
                ParsedLine::ListElementContinuation(line) => lines.push(Line::raw(line.to_string())),
                ParsedLine::QuoteStart(line) => lines.push(View::create_quote(line)),
                ParsedLine::QuoteContinuation(line) => lines.push(View::create_quote(line))
            }
        }

        let paragraph = Paragraph::new(Text::from(lines))
            .block(
                Block::default()
                    .padding(Padding::new(VIEW_PADDING_LEFT, VIEW_PADDING_RIGHT, VIEW_PADDING_TOP, VIEW_PADDING_BOTTOM))
            )
            .wrap(Wrap { trim: false })
            .scroll((self.scroll, 0));

        (paragraph, parser.get_links().clone())
    }
}

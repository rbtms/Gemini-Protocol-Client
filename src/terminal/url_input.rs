use ratatui::{
    style::{Style, Color,},
    widgets::{Block, Borders, Paragraph, Padding}
};

const CURSOR_CHAR: char = '|';

#[derive(Default)]
pub struct UrlInput {
    text: String,
    cursor_pos: usize,
    visible: bool,
}

impl UrlInput {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            cursor_pos: 0,
            visible: false,
        }
    }

    // Render the input as a widget, including the cursor.
    pub fn build(&self) -> Paragraph<'static> {
        // Create the text with the cursor inserted at the correct position
        let mut display_text = self.text.clone();

        if self.visible {
            // Insert the cursor as a special character at the cursor position
            if self.cursor_pos <= display_text.len() {
                display_text.insert(self.cursor_pos, CURSOR_CHAR);
            }
        }

        // Create a `Paragraph` widget to render the input with the cursor.
        Paragraph::new(display_text)
            .block(
                Block::default()
                    .title("URL")
                    .borders(Borders::ALL)
                    .padding(Padding::new(2, 2, 0, 0))
                    .style(Style::default().fg(Color::LightGreen)),
            )
    }
    pub fn get_text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor_pos = self.text.len();
    }

    pub fn add_char(&mut self, c: char) {
        self.text.insert(self.cursor_pos, c);
        self.cursor_pos += 1;
    }

    pub fn remove_last_char(&mut self) {
        if self.cursor_pos > 0 {
            self.text.pop();
            self.cursor_pos -= 1;
        }
    }

    pub fn remove_next_char(&mut self) {
        if self.cursor_pos < self.text.len() {
            self.text.remove(self.cursor_pos);
        }
    }

    pub fn move_cursor_left(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
        }
    }

    pub fn move_cursor_right(&mut self) {
        if self.cursor_pos < self.text.len() {
            self.cursor_pos += 1;
        }
    }

    pub fn move_cursor_start(&mut self) {
        self.cursor_pos = 0;
    }

    pub fn move_cursor_end(&mut self) {
        self.cursor_pos = self.text.len();
    }

    // Toggle the visibility of the input.
    pub fn toggle_visibility(&mut self) {
        self.visible = !self.visible;
    }

    // Check if the input is currently visible.
    pub fn is_visible(&self) -> bool {
        self.visible
    }
}

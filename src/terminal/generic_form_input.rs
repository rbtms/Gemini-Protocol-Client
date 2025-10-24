use ratatui::{
    style::{Style, Color},
    widgets::{Block, Borders, Paragraph, Padding}
};

const CURSOR_CHAR: char = '|';

pub struct GenericFormData {
    pub text: String,
    pub cursor_pos: usize,
    pub visible: bool,
    pub form_title: String,
    pub border_color: Color
}

pub trait GenericFormInput {
    //fn new() -> Self;
    fn data(&self) -> &GenericFormData;
    fn data_mut(&mut self) -> &mut GenericFormData;

    fn build(&self) -> Paragraph<'static> {
        // Create the text with the cursor inserted at the correct position
        let mut display_text = self.data().text.clone();

        if self.data().visible {
            // Insert the cursor as a special character at the cursor position
            if self.data().cursor_pos <= display_text.len() {
                display_text.insert(self.data().cursor_pos, CURSOR_CHAR);
            }
        }

        // Create a `Paragraph` widget to render the input with the cursor.
        Paragraph::new(display_text)
            .block(
                Block::default()
                    .title(self.data().form_title.to_string())
                    .borders(Borders::ALL)
                    .padding(Padding::new(2, 2, 0, 0))
                    .style(Style::default().fg(self.data().border_color)),
            )
    }

    fn get_text(&self) -> &str {
        &self.data().text
    }

    fn set_text(&mut self, text: &str) {
        let data = self.data_mut();
        data.text = text.to_string();
        data.cursor_pos = text.len();
    }

    fn set_title(&mut self, title: &str) {
        self.data_mut().form_title = title.to_string();
    }

    fn add_char(&mut self, c: char) {
        let data = self.data_mut();
        data.text.insert(data.cursor_pos, c);
        data.cursor_pos += 1;
    }

    fn remove_next_char(&mut self) {
        let data = self.data_mut();
        if data.cursor_pos < data.text.len() {
            data.text.remove(data.cursor_pos);
        }
    }

    fn remove_prev_char(&mut self) {
        let data = self.data_mut();
        if data.cursor_pos > 0 {
            data.cursor_pos -= 1;
            data.text.remove(data.cursor_pos);
        }
    }

    fn move_cursor_left(&mut self) {
        let data = self.data_mut();
        if data.cursor_pos > 0 {
            data.cursor_pos -= 1;
        }
    }

    fn move_cursor_right(&mut self) {
        let data = self.data_mut();
        if data.cursor_pos < data.text.len() {
            data.cursor_pos += 1;
        }
    }

    fn move_cursor_start(&mut self) {
        let data = self.data_mut();
        data.cursor_pos = 0;
    }

    fn move_cursor_end(&mut self) {
        let data = self.data_mut();
        data.cursor_pos = data.text.len();
    }

    // Toggle the visibility of the input.
    fn toggle_visibility(&mut self) {
        let data = self.data_mut();
        data.visible = !data.visible;
    }

    fn show(&mut self) {
        let data = self.data_mut();
        data.visible = true;
    }

    fn hide(&mut self) {
        let data = self.data_mut();
        data.visible = false;
    }

    // Check if the input is currently visible.
    fn is_visible(&self) -> bool {
        let data = self.data();
        data.visible
    }
}

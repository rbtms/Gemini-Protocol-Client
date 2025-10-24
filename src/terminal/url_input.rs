use ratatui::style::Color;
use crate::terminal::generic_form_input::GenericFormInput;
use crate::terminal::generic_form_input::GenericFormData;

pub struct UrlInput {
    data: GenericFormData
}

impl GenericFormInput for UrlInput {
    fn data(&self) -> &GenericFormData { &self.data }
    fn data_mut(&mut self) -> &mut GenericFormData { &mut self.data }
}

impl UrlInput {
    pub fn new() -> Self {
        Self {
            data: GenericFormData {
                text: String::new(),
                cursor_pos: 0,
                visible: false,
                form_title: String::from("URL"),
                border_color: Color::Green
            }
        }
    }
}
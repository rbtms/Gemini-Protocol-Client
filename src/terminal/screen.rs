use std::io::stdout;
use crossterm::execute;
use ratatui::{DefaultTerminal, Frame};
use ratatui::layout::Rect;
use crossterm::event::{EnableMouseCapture, DisableMouseCapture};
use crate::capsule::Capsule;
use crate::terminal::generic_form_input::GenericFormInput;
use crate::url_utils;
use crate::terminal::view::View;
use crate::terminal::view_link::ViewLink;
use crate::terminal::url_input::UrlInput;
use crate::terminal::form_input::FormInput;

const HEIGHT_URL_INPUT: u16 = 3;

pub struct Screen {
    view: View,
    terminal: DefaultTerminal,
    stdout: std::io::Stdout,
    url_input: UrlInput,
    form_input: FormInput
}

impl Screen {
    pub fn new() -> Self {
        // Enable mouse capture
        let mut stdout = stdout();
        execute!(stdout, EnableMouseCapture).unwrap();

        Screen {
            view: View::new(),
            terminal: Screen::get_terminal(),
            stdout,
            url_input: UrlInput::new(),
            form_input: FormInput::new()
        }
    }

    /// Initializes the ratatui terminal and sets up color-eyre for error handling.
    /// This function is called during screen initialization to ensure proper terminal setup.
    fn get_terminal() -> DefaultTerminal {
        color_eyre::install().unwrap();
        ratatui::init()
    }

    /// Retrieves a mutable reference to the view component of the screen.
    /// This allows external code to modify the view state, such as updating links or content.
    pub fn get_mut_view(&mut self) -> &mut View {
        &mut self.view
    }

    pub fn get_mut_url_input(&mut self) -> &mut UrlInput {
        &mut self.url_input
    }

    pub fn get_mut_form_input(&mut self) -> &mut FormInput {
        &mut self.form_input
    }

    fn remove_port(s: &str) -> String {
        // Remove port on URLs. Some addresses add it.
        if s.ends_with(":1965/") {
            s.strip_suffix(":1965/").unwrap().trim().to_string()

        } else if s.ends_with(":1965") {
            s.strip_suffix(":1965").unwrap().trim().to_string()
        } else {
            s.to_string()
        }
    }

    /// Renders the current state of the screen based on the provided capsule data.
    /// Parses the body content and links from the capsule, then renders them
    ///
    /// # Arguments:
    /// - capsule: A reference to the capsule containing the body content and URL.
    pub fn draw(&mut self, capsule: &Capsule) {
        self.view.empty_links();

        self.terminal.draw(|frame: &mut Frame| {
            let total_area = frame.area();
            let (view_widget, links) = self.view.build(&capsule.body, total_area.width);

            // Add found urls
            for (partial_url, row, col_start, col_end, link_code) in links {
                let mut url = partial_url.clone();
                if !partial_url.starts_with("gemini://") && !partial_url.starts_with("capsule:") {
                    if partial_url.starts_with("//") {
                        url = url.replacen("//", "gemini://", 1);
                    } else {
                        url = url_utils::concat_url(&capsule.url, &partial_url);
                    }
                }

                url = Screen::remove_port(&url);
                self.view.add_link(ViewLink::new(url, row, col_start, col_end, &link_code));
            }

            // Render widgets
            if (self.url_input.is_visible() || self.form_input.is_visible()) && total_area.height > HEIGHT_URL_INPUT {
                let generic_form_widget = if self.url_input.is_visible() {
                    self.url_input.build()

                } else {
                    self.form_input.build()
                };

                let view_area = Rect::new(0, 0, total_area.width, total_area.height-HEIGHT_URL_INPUT);
                let generic_input_area = Rect::new(0, total_area.height-HEIGHT_URL_INPUT, total_area.width, HEIGHT_URL_INPUT);

                frame.render_widget(view_widget, view_area);
                frame.render_widget(generic_form_widget, generic_input_area);
            } else {
                frame.render_widget(view_widget, total_area);
            }
        }).unwrap();
    }

    /// Quits the screen by disabling mouse capture and restoring the terminal to its original state.
    pub fn quit(&mut self) {
        // Disable mouse capture before quitting
        execute!(self.stdout, DisableMouseCapture).unwrap();
        ratatui::restore();
    }
}

use std::io::stdout;
use crossterm::execute;
use ratatui::{DefaultTerminal, Frame};
use ratatui::layout::Rect;
use crossterm::event::{EnableMouseCapture, DisableMouseCapture};
use crate::capsule::Capsule;
use crate::url_utils;
use crate::terminal::view::View;
use crate::terminal::view_link::ViewLink;
use crate::terminal::url_input::UrlInput;

pub struct Screen {
    view: View,
    terminal: DefaultTerminal,
    stdout: std::io::Stdout,
    url_input: UrlInput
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
            url_input: UrlInput::new()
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
    pub fn get_view(&mut self) -> &mut View {
        &mut self.view
    }

    pub fn get_url_input(&mut self) -> &mut UrlInput {
        &mut self.url_input
    }

    /// Renders the current state of the screen based on the provided capsule data.
    /// Parses the body content and links from the capsule, then renders them
    ///
    /// # Arguments:
    /// - capsule: A reference to the capsule containing the body content and URL.
    pub fn draw(&mut self, capsule: &Capsule) {
        self.view.empty_links();
        let url_input = &self.url_input;

        self.terminal.draw(|frame: &mut Frame| {
            let total_area = &frame.area();
            // TODO: Set a minimum/maximum of pixels
            let (view_area, url_input_area) = if url_input.is_visible() {
                (Screen::get_v_rect(total_area, 0, 93),
                 Screen::get_v_rect(total_area, 93, 100))
            } else {
                (Screen::get_v_rect(total_area,0, 100),
                 Screen::get_v_rect(total_area, 100, 100))
            };

            let (view_widget, links) = self.view.build(&capsule.body, total_area.width);
            for (partial_url, row, col_start, col_end) in links {
                let mut url = partial_url.clone();
                if !partial_url.starts_with("gemini://") && !partial_url.starts_with("capsule:") {
                    url = url_utils::concat_url(&capsule.url, &partial_url);
                }
                self.view.add_link(ViewLink::new(url, row, col_start, col_end ));
            }
            let url_input_widget = self.url_input.build();

            frame.render_widget(view_widget, view_area);
            frame.render_widget(url_input_widget, url_input_area);
        }).unwrap();
    }

    fn get_v_rect(total_area: &Rect, v_start_percent: u16, v_end_percent: u16) -> Rect {
        // Ensure percentages are within valid bounds (0-100)
        let start_y = total_area.y + (total_area.height * v_start_percent / 100);
        let end_y = total_area.y + (total_area.height * v_end_percent / 100);
        let height = end_y - start_y;

        // Return the rectangle representing the vertical slice of the screen
        Rect {
            x: total_area.x,       // Start at the same x-coordinate as the full screen area
            y: start_y,            // Start the rectangle from the calculated y position
            width: total_area.width, // Use the full width
            height,                 // Set the height based on the start and end percentages
        }
    }

    /// Quits the screen by disabling mouse capture and restoring the terminal to its original state.
    pub fn quit(&mut self) {
        // Disable mouse capture before quitting
        execute!(self.stdout, DisableMouseCapture).unwrap();
        ratatui::restore();
    }
}

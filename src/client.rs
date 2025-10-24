use std::io::Write;
use crossterm::event::{self, Event, KeyCode, MouseEvent, MouseEventKind};
use crossterm::event::MouseButton::Left;
use chrono::{Local};
use crate::bookmark_manager::BookmarkManager;
use crate::tls_client;
use crate::response;
use response::Response;
use crate::terminal;
use terminal::screen::Screen;
use crate::url_utils;
use crate::history_manager;
use history_manager::History;
use crate::session_history;
use session_history::SessionHistory;
use crate::image;
use crate::capsule;
use capsule::Capsule;
use crate::constants::*;


const MAX_CONNECTION_ATTEMPTS: u16 = 10;

pub fn log(message: &str) {
    let now: chrono::DateTime<chrono::Local> = Local::now();
    let timestamp = now.format("%Y-%m-%d %H:%M:%S").to_string();

    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("log.txt")
        .expect("Failed to open log file");

    writeln!(file, "[{}] {}", timestamp, message)
        .expect("Failed to write to log file");
}

#[derive(PartialEq)]
enum ClientMode {
    ViewInput,
    UrlInput
}

pub struct GeminiClient {
    screen: Screen,
    history: History,
    session_history: SessionHistory,
    bookmark_manager: BookmarkManager,
    actual_capsule: Capsule,
    mode: ClientMode,
    is_quit: bool
}

impl GeminiClient {
    /// Creates a new instance of the client with an initialized screen, history, and empty capsule.
    pub fn new() -> Self {
        GeminiClient {
            screen: Screen::new(),
            history: History::new(),
            session_history: SessionHistory::new(),
            bookmark_manager: BookmarkManager::new(),
            actual_capsule: Capsule::empty(),
            mode: ClientMode::ViewInput,
            is_quit: false
        }
    }

    /// Fetches a response from a given URL using TLS and returns a `Response` object.
    ///
    /// # Arguments
    /// - url - A string slice representing the URL to fetch.
    ///
    /// # Returns
    /// - A Response object containing the status code, URL, and metadata.
    fn get_page(url: &str) -> Response {
        let response_result = tls_client::get_page(url);
        let response = response_result.unwrap_or(
            Response::connection_error(url)
        );

        log(&format!("{url} -> {} {:?}", response.status_code, response.meta));
        response
    }

    pub fn navigate_to(&mut self, url: &str) {
        self._navigate_to(url, 0);
        self.screen.get_mut_view().scroll_start();
    }

    pub fn navigate_to_with_scroll(&mut self, url: &str, scroll: u16) {
        self._navigate_to(url, 0);
        self.screen.get_mut_view().set_scroll(scroll);
    }

    fn _navigate_to(&mut self, url: &str, attempts: u16) {
        // Remove protocol
        let url = if url.starts_with("gemini://") {
            url.strip_prefix("gemini://").unwrap()
        } else {
            url
        };

        self.history.add_url(url);
        self.session_history.add_url(url);
        self.screen.get_mut_view().empty_links();
        self.screen.get_mut_url_input().set_text(url);

        let response = GeminiClient::get_page(url);

        self.actual_capsule = match url {
            URL_CAPSULE_HISTORY => self.history.to_capsule(),
            URL_CAPSULE_BOOKMARKS => self.bookmark_manager.to_capsule(),
            _ => {
                let status_code = response.status_code;
                let meta = &response.meta;

                match status_code {
                    // Input request
                    10..=11 => Capsule::new(&response.url, &format!("{status_code} {meta}: Couldn't connect to {url}")),
                    // Success
                    20 => {
                        self.history.add_url(&response.url);
                        if meta == "image/jpeg" {
                            image::show_image(&response.body);
                            Capsule::new(&response.url, "Image Downloaded")
                        } else {
                            Capsule::from_response(&response)
                        }
                    },
                    // Redirection
                    30..=31 => {
                        if attempts < MAX_CONNECTION_ATTEMPTS {
                            self._navigate_to(&url_utils::concat_url(url, meta), attempts+1);
                            self.actual_capsule.clone()
                        } else {
                            Capsule::new(&response.url, &format!("{status_code} {meta}: Reached maximum redirect attempts to {url}."))
                        }
                    },
                    // Temporary failure
                    40..=41 => {
                        if attempts < MAX_CONNECTION_ATTEMPTS {
                            self._navigate_to(url, attempts+1);
                            self.actual_capsule.clone()
                        } else {
                            Capsule::new(&response.url, &format!("{status_code} {meta}: Reached maximum connection attempts to {url}."))
                        }
                    },
                    // Permanent failure
                    50..=59 => {
                        Capsule::new(&response.url, &format!("{status_code} {meta}: Couldn't connect to {url}"))
                    },
                    // Certificate request
                    60..=62 => {
                        Capsule::new(&response.url, &format!("{status_code} {meta}: Couldn't connect to {url}"))
                    }
                    _ => {
                        Capsule::from_response(&response)
                    }
                }
            }
        }
    }

    fn set_session_scroll(&mut self, scroll: u16) {
        log(&format!("{scroll}"));
        self.session_history.set_actual_scroll(scroll);
    }

    pub fn handle_view_event(&mut self, event: Event) {
        match event {
             Event::Key(key_event) => {
                match key_event.code {
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc =>
                        self.is_quit = true,
                    KeyCode::Char('h') | KeyCode::Char('H') => self.navigate_to(URL_CAPSULE_HISTORY),
                    KeyCode::Char('b') | KeyCode::Char('B') => self.navigate_to(URL_CAPSULE_BOOKMARKS),
                    KeyCode::Char('d') | KeyCode::Char('D') => {
                        let url = &self.actual_capsule.url;

                        if self.bookmark_manager.has_bookmark(url) {
                            self.bookmark_manager.remove_bookmark(url).unwrap();
                        } else {
                            self.bookmark_manager.add_bookmark(url).unwrap();
                        }
                    },
                    KeyCode::Home => {
                        let scroll = self.screen.get_mut_view().scroll_start();
                        self.set_session_scroll(scroll);
                    },
                    KeyCode::End       => {
                        let scroll = self.screen.get_mut_view().scroll_end();
                        self.set_session_scroll(scroll);
                    },
                    KeyCode::Up        => {
                        let scroll = self.screen.get_mut_view().scroll_down();
                        self.set_session_scroll(scroll);
                    },
                    KeyCode::Down      => {
                        let scroll = self.screen.get_mut_view().scroll_up();
                        self.set_session_scroll(scroll);
                    },
                    KeyCode::PageUp    => {
                        let scroll = self.screen.get_mut_view().scroll_pageup();
                        self.set_session_scroll(scroll);
                    },
                    KeyCode::PageDown  => {
                        let scroll = self.screen.get_mut_view().scroll_pagedown();
                        self.set_session_scroll(scroll);
                    },
                    KeyCode::Backspace => {
                        if let Some(entry) = self.session_history.move_previous() {
                            let url = entry.get_url().to_string();
                            let scroll = entry.get_scroll();
                            self.navigate_to_with_scroll(&url, scroll);
                        }
                    },
                    KeyCode::F(6) | KeyCode::Char(':') => {
                        let url_input = self.screen.get_mut_url_input();
                        url_input.toggle_visibility();
                        self.mode = ClientMode::UrlInput;
                    },
                    _ => {}
                }
            },
            Event::Mouse(mouse_event) => {
                self.handle_view_mouse_event(mouse_event);
            },
            _ => {}
        }
    }

    pub fn handle_view_mouse_event(&mut self, mouse_event: MouseEvent) {
        match mouse_event.kind {
            MouseEventKind::ScrollDown => {
                let scroll = self.screen.get_mut_view().scroll_up();
                self.set_session_scroll(scroll);
            },
            MouseEventKind::ScrollUp   => {
                let scroll = self.screen.get_mut_view().scroll_down();
                self.set_session_scroll(scroll);
            },
            MouseEventKind::Down(Left) => {
                let col = mouse_event.column;
                let row = mouse_event.row;
                let url_option = self.screen.get_mut_view().get_link_from_coord(row, col);

                if let Some(url) = url_option {
                    self.navigate_to(&url);
                }
            },
            _ => {}
        };
    }

    pub fn handle_url_input_event(&mut self, event: Event) {
        match event {
            Event::Key(key_event) => {
                match key_event.code {
                    KeyCode::Char(c) => self.screen.get_mut_url_input().add_char(c),
                    KeyCode::Backspace =>  self.screen.get_mut_url_input().remove_last_char(),
                    KeyCode::Left => self.screen.get_mut_url_input().move_cursor_left(),
                    KeyCode::Right => self.screen.get_mut_url_input().move_cursor_right(),
                    KeyCode::Home => self.screen.get_mut_url_input().move_cursor_start(),
                    KeyCode::End => self.screen.get_mut_url_input().move_cursor_end(),
                    KeyCode::Delete => self.screen.get_mut_url_input().remove_next_char(),
                    KeyCode::Enter => {
                        let url_input = self.screen.get_mut_url_input();
                        let text = url_input.get_text().to_string();

                        url_input.toggle_visibility();
                        self.mode = ClientMode::ViewInput;
                        self.navigate_to(&text);
                    }
                    KeyCode::F(6) | KeyCode::Esc => {
                        let url_input = self.screen.get_mut_url_input();
                        url_input.toggle_visibility();
                        self.mode = ClientMode::ViewInput;
                    },
                    _ => {}
                }
            },
            Event::Mouse(mouse_event) => {
                // Allow view mouse input during URL input as well
                self.handle_view_mouse_event(mouse_event);
            },
            _ => {}
        }
    }

    pub fn event_loop(&mut self) {
        let event = event::read().unwrap();
        match self.mode {
            ClientMode::ViewInput => self.handle_view_event(event),
            ClientMode::UrlInput  => self.handle_url_input_event(event)
        }
    }

    pub fn run(&mut self) {
        while !self.is_quit {
            self.screen.draw(&self.actual_capsule);
            self.event_loop();
        }

        self.screen.quit();
    }
}

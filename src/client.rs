use std::io::Write;
use crossterm::event::{self, Event, KeyCode, MouseEvent, MouseEventKind};
use crossterm::event::MouseButton::Left;
use chrono::{Local};
use crate::bookmark_manager::BookmarkManager;
use crate::tls_client::GeminiTlsStream;
use crate::response;
use response::Response;
use crate::terminal;
use terminal::screen::Screen;
use crate::url_utils;
use crate::history_manager;
use history_manager::History;
use crate::session_history;
use session_history::SessionHistory;
use crate::mimetype;
use crate::capsule;
use capsule::Capsule;
use crate::constants::*;
use crate::terminal::generic_form_input::GenericFormInput;
use crate::data_directory;

const MAX_CONNECTION_ATTEMPTS: u16 = 5; // 5 attempts as per the specification

pub fn log(message: &str) {
    let now: chrono::DateTime<chrono::Local> = Local::now();
    let timestamp = now.format("%Y-%m-%d %H:%M:%S").to_string();
    let path_log_file = data_directory::get_filepath(PATH_LOG_FILE).unwrap();

    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path_log_file)
        .expect("Failed to open log file");

    writeln!(file, "[{}] {}", timestamp, message)
        .expect("Failed to write to log file");
}

#[derive(PartialEq)]
enum ClientInputMode {
    View,
    Url,
    Form,
    UrlCode
}

pub struct GeminiClient {
    stream: GeminiTlsStream,
    screen: Screen,
    history: History,
    session_history: SessionHistory,
    bookmark_manager: BookmarkManager,
    actual_capsule: Capsule,
    mode: ClientInputMode,
    is_quit: bool
}

impl GeminiClient {
    /// Creates a new instance of the client with an initialized screen, history, and empty capsule.
    pub fn new() -> Self {
        GeminiClient {
            stream: GeminiTlsStream::new(),
            screen: Screen::new(),
            history: History::new(),
            session_history: SessionHistory::new(),
            bookmark_manager: BookmarkManager::new(),
            actual_capsule: Capsule::empty(),
            mode: ClientInputMode::View,
            is_quit: false
        }
    }

    pub fn get_last_history_url(&self) -> Option<&str> {
        if let Some(entry) = self.history.get_last_entry() {
            Some(entry.get_url())
        } else {
            None
        }
    }

    /// Fetches a response from a given URL using TLS and returns a Response object.
    /// If there has been an error, return a error response.
    ///
    /// # Arguments
    /// - url - A string slice representing the URL to fetch.
    ///
    /// # Returns
    /// - A Response object containing the status code, URL, and metadata.
    fn get_page(&mut self, url: &str, use_certificate: bool) -> Response {
        // Create a new connection if it's not connected, the hostname changed or there has
        // been a request to use certificate
        if !self.stream.is_connected()
            || self.stream.get_hostname() != url_utils::get_hostname(url)
            || (!self.stream.is_using_certificate() && use_certificate) {
            log(&format!("New connection to {url} with certificate = {use_certificate}"));

            self.stream.close();
            if let Err(err) = self.stream.connect(url, use_certificate) {
                return Response::connection_error(url, &*err);
            }
        }

        let response_result = self.stream.get_page(url);
        let response = response_result.unwrap_or_else(|err| {
            Response::connection_error(url, &*err)
        });

        log(&format!("{url} -> {} {:?} cert={}", response.status_code, response.meta, self.stream.is_using_certificate()));
        response
    }

    pub fn navigate_to(&mut self, url: &str, use_cache: bool) {
        self._navigate_to(url, 0, use_cache, false);
        self.screen.get_mut_view().scroll_start();
    }

    pub fn navigate_to_with_scroll(&mut self, url: &str, scroll: u16, use_cache: bool) {
        self._navigate_to(url, 0, use_cache, false);
        self.screen.get_mut_view().set_scroll(scroll);
    }

    fn _navigate_to(&mut self, url: &str, attempts: u16, use_cache: bool, use_certificate: bool) {
        // Remove protocol
        let url = if url.starts_with("gemini://") {
            url.strip_prefix("gemini://").unwrap()
        } else {
            url
        };

        self.screen.get_mut_view().empty_links();
        self.screen.get_mut_url_input().set_text(url);

        // Check if the last page is cached and if so, retrieve it
        if use_cache
            && let Some(capsule) = self.session_history.get_capsule_cached(url) {
                self.actual_capsule = capsule.clone();
                return;
        }

        self.history.add_url(url);
        self.actual_capsule = match url {
            URL_CAPSULE_HISTORY => self.history.to_capsule(),
            URL_CAPSULE_BOOKMARKS => self.bookmark_manager.to_capsule(),
            _ => {
                let response = self.get_page(url, use_certificate);

                let status_code = response.status_code;
                let meta = &response.meta;

                match status_code {
                    // Input request
                    10..=11 => {
                        self.screen.get_mut_url_input().hide();
                        self.screen.get_mut_form_input().show();
                        self.screen.get_mut_form_input().set_title(response.get_meta());

                        self.mode = ClientInputMode::Form;

                        // If it goes back, dont go back to the form, but to the page with the form link
                        self.session_history.move_previous();

                        // Dont change the page, but switch the URL to the requested endpoint
                        let mut capsule = self.actual_capsule.clone();
                        capsule.set_url(&response.url);
                        capsule
                    }
                    // Success
                    20 => {
                        self.history.add_url(&response.url);

                        if meta.contains("text") {
                            Capsule::from_response(&response)
                        } else {
                            let file_path = mimetype::download_and_open_file(&response.body,
                                &url_utils::get_resource_name(&response.url));
                            Capsule::new(&response.url, &format!("File downloaded to {file_path}"))
                        }
                    },
                    // Redirection
                    30..=31 => {
                        if attempts < MAX_CONNECTION_ATTEMPTS {
                            self._navigate_to(&url_utils::concat_url(url, meta), attempts+1, false, false);
                            self.actual_capsule.clone()
                        } else {
                            Capsule::new(&response.url, &format!("{status_code} {meta}: Reached maximum redirect attempts to {url}"))
                        }
                    },
                    // Temporary failure
                    40..=41 => {
                        Capsule::new(&response.url, &format!("{status_code} {meta}: Couldn't connect to {url}"))
                    },
                    // Permanent failure
                    50..=59 => {
                        Capsule::new(&response.url, &format!("{status_code} {meta}: Couldn't connect to {url}"))
                    },
                    // Certificate request
                    60 => {
                        if attempts < MAX_CONNECTION_ATTEMPTS {
                            self._navigate_to(url, attempts+1, use_cache, true);
                            self.actual_capsule.clone()
                        } else {
                            Capsule::new(&response.url, &format!("{status_code} {meta}: Couldn't connect to {url}"))
                        }
                    },
                    61..=62 => {
                        Capsule::new(&response.url, &format!("{status_code} {meta}: Couldn't connect to {url}"))
                    },
                    _ => {
                        Capsule::from_response(&response)
                    }
                }
            }
        };

        self.session_history.add_url(url, &self.actual_capsule);
    }

    fn set_session_scroll(&mut self, scroll: u16) {
        self.session_history.set_actual_scroll(scroll);
    }

    pub fn run(&mut self) {
        while !self.is_quit {
            self.screen.draw(&self.actual_capsule);
            self.event_loop();
        }

        self.screen.quit();
    }
}

/*
    Input related methods
 */
impl GeminiClient {
        fn handle_scroll_keys(&mut self, event: Event) {
        if let Event::Key(key_event) = event {
            match key_event.code {
                KeyCode::Home | KeyCode::Char('g') => {
                    let scroll = self.screen.get_mut_view().scroll_start();
                    self.set_session_scroll(scroll);
                },
                KeyCode::End | KeyCode::Char('G') => {
                    let scroll = self.screen.get_mut_view().scroll_end();
                    self.set_session_scroll(scroll);
                },
                KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('K') => {
                    let scroll = self.screen.get_mut_view().scroll_down();
                    self.set_session_scroll(scroll);
                },
                KeyCode::Down | KeyCode::Char('j') | KeyCode::Char('J')  => {
                    let scroll = self.screen.get_mut_view().scroll_up();
                    self.set_session_scroll(scroll);
                },
                KeyCode::PageUp => {
                    let scroll = self.screen.get_mut_view().scroll_pageup();
                    self.set_session_scroll(scroll);
                },
                KeyCode::PageDown => {
                    let scroll = self.screen.get_mut_view().scroll_pagedown();
                    self.set_session_scroll(scroll);
                },
                _ => {}
            }
        }
    }

    pub fn handle_view_event(&mut self, event: Event) {
        match event {
             Event::Key(key_event) => {
                match key_event.code {
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc =>
                        self.is_quit = true,
                    KeyCode::Char('h') | KeyCode::Char('H') => self.navigate_to(URL_CAPSULE_HISTORY, false),
                    KeyCode::Char('b') | KeyCode::Char('B') => self.navigate_to(URL_CAPSULE_BOOKMARKS, false),
                    KeyCode::Char('d') | KeyCode::Char('D') => {
                        let url = &self.actual_capsule.get_url();

                        if self.bookmark_manager.has_bookmark(url) {
                            self.bookmark_manager.remove_bookmark(url).unwrap();
                        } else {
                            self.bookmark_manager.add_bookmark(url).unwrap();
                        }
                    },
                    KeyCode::Char('f') | KeyCode::Char('F') => {
                        self.mode = ClientInputMode::UrlCode;
                        self.screen.get_mut_view().set_link_code_display(true);
                    },
                    KeyCode::Backspace => {
                        if let Some(entry) = self.session_history.move_previous() {
                            let url = entry.get_url().to_string();
                            let scroll = entry.get_scroll();
                            self.navigate_to_with_scroll(&url, scroll, true);
                        }
                    },
                    KeyCode::F(5) => {
                        let url = self.actual_capsule.get_url().to_string();
                        // Refresh cache on F5
                        self.navigate_to_with_scroll(&url, self.session_history.get_actual_scroll(), false);
                    },
                    KeyCode::F(6) | KeyCode::Char(':') => {
                        let url_input = self.screen.get_mut_url_input();
                        url_input.toggle_visibility();
                        self.mode = ClientInputMode::Url;
                    },
                    _ => {
                        self.handle_scroll_keys(event)

                    }
                }
            },
            Event::Mouse(mouse_event) => {
                self.handle_view_mouse_event(mouse_event);
            },
            _ => {}
        }
    }

    pub fn handle_url_number_event(&mut self, event: Event) {
        match event {
            Event::Key(key_event) => {
                match key_event.code {
                    KeyCode::Esc | KeyCode::Char('f') | KeyCode::Char('F') => {
                        self.mode = ClientInputMode::View;
                        self.screen.get_mut_view().set_link_code_display(false);
                    }
                    KeyCode::Char(c) => {
                        let view = self.screen.get_mut_view();
                        view.push_link_code_char(c);

                        // Check if we have a link and copy out what we need
                        let maybe_url = view.get_code_link()
                            .map(|link| link.get_url().to_string());

                        // if there was a link, reset the buffer and act on it
                        if let Some(url) = maybe_url {
                            view.set_link_code_display(false);

                            self.mode = ClientInputMode::View;
                            self.navigate_to(&url, false);
                        // If there are no more available codes, reset it as well
                        } else if view.is_current_code_too_long() || !view.is_current_code_valid() {
                            view.set_link_code_display(false);
                            self.mode = ClientInputMode::View;
                        }
                    },
                    _ => self.handle_scroll_keys(event),
                }
            }
            Event::Mouse(mouse_event) => {
                self.handle_view_mouse_event(mouse_event);
            }
            _ => {}
        }
    }

    pub fn handle_generic_form_event(&mut self, event: Event) {
        let form: &mut dyn GenericFormInput = if self.mode == ClientInputMode::Url {
            self.screen.get_mut_url_input() as &mut dyn GenericFormInput
        } else {
            self.screen.get_mut_form_input() as &mut dyn GenericFormInput
        };

        match event {
            Event::Key(key_event) => {
                match key_event.code {
                    KeyCode::Char(c) => form.add_char(c),
                    KeyCode::Backspace =>  form.remove_prev_char(),
                    KeyCode::Left => form.move_cursor_left(),
                    KeyCode::Right => form.move_cursor_right(),
                    KeyCode::Home => form.move_cursor_start(),
                    KeyCode::End => form.move_cursor_end(),
                    KeyCode::Delete => form.remove_next_char(),
                    KeyCode::Enter => {
                        match self.mode {
                            ClientInputMode::Url => {
                                let text = form.get_text().to_string();
                                form.hide();

                                self.mode = ClientInputMode::View;
                                self.navigate_to(&text, false);
                            },
                            ClientInputMode::Form => {
                                let text = form.get_text().to_string();
                                form.hide();

                                self.mode = ClientInputMode::View;
                                let queried_url = format!("{}?{}", self.actual_capsule.get_url(), text);
                                self.navigate_to(&queried_url, false);
                            },
                            _ => {}
                        }
                    },
                    KeyCode::F(6) => {
                        form.hide();

                        if self.mode == ClientInputMode::Form {
                            let url_input = self.screen.get_mut_url_input();
                            url_input.toggle_visibility();

                            self.mode = ClientInputMode::Url;
                        } else {
                            self.mode = ClientInputMode::View;
                        }
                    },
                    KeyCode::Esc => {
                        form.hide();
                        self.mode = ClientInputMode::View;
                    }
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
                    // Leave url input mode on link click
                    self.screen.get_mut_view().set_link_code_display(false);
                    self.mode = ClientInputMode::View;

                    self.navigate_to(&url,false);
                }
            },
            _ => {}
        };
    }


    pub fn event_loop(&mut self) {
        let event = event::read().unwrap();
        match self.mode {
            ClientInputMode::View  => self.handle_view_event(event),
            ClientInputMode::Url   => self.handle_generic_form_event(event),
            ClientInputMode::Form  => self.handle_generic_form_event(event),
            ClientInputMode::UrlCode => self.handle_url_number_event(event),
        }
    }

}

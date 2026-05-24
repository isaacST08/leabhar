use std::{error::Error, io};

use ratatui::{
    Terminal,
    backend::{Backend, CrosstermBackend},
    crossterm::{
        event::{
            self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind,
            KeyModifiers,
        },
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
};

pub mod app;
pub mod ui;
use crate::{
    app::{App, CurrentNewBookmarkField, CurrentScreen},
    ui::ui,
};

pub fn main() -> Result<(), Box<dyn Error>> {
    // Setup terminal.
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app.
    let mut app = App::new();
    let res = run_app(&mut terminal, &mut app);

    // Restore terminal.
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture,
    )?;
    terminal.show_cursor()?;

    if let Ok(do_print) = res {
        if do_print {
            app.print_bookmarks();
        }
    } else if let Err(err) = res {
        println!("{err:?}");
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> io::Result<bool>
where
    io::Error: From<B::Error>,
{
    loop {
        terminal.draw(|frame| ui(frame, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == event::KeyEventKind::Release {
                // Skip events that are not KeyEventKind::Press.
                continue;
            }

            match app.current_screen {
                CurrentScreen::Main => match key.code {
                    KeyCode::Char('n') => {
                        app.current_screen = CurrentScreen::NewDocument;
                        app.current_new_bookmark_field = Some(CurrentNewBookmarkField::Name);
                    }
                    KeyCode::Char('q') => {
                        app.current_screen = CurrentScreen::Exiting;
                    }
                    KeyCode::Char('j') | KeyCode::Down => app.bookmarks_table_state.select_next(),
                    KeyCode::Char('k') | KeyCode::Up => app.bookmarks_table_state.select_previous(),
                    KeyCode::Char('l') | KeyCode::Right => {
                        app.bookmarks_table_state.select_next_column()
                    }
                    KeyCode::Char('h') | KeyCode::Left => {
                        app.bookmarks_table_state.select_previous_column()
                    }
                    _ => {}
                },

                CurrentScreen::Exiting => match key.code {
                    KeyCode::Char('y') => {
                        return Ok(true);
                    }
                    KeyCode::Char('n') | KeyCode::Char('q') => {
                        return Ok(false);
                    }
                    _ => {}
                },

                CurrentScreen::NewDocument if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Enter => {
                        if let Some(field) = &app.current_new_bookmark_field {
                            use CurrentNewBookmarkField::*;
                            match field {
                                Cancel => {
                                    app.current_screen = CurrentScreen::Main;
                                    app.current_new_bookmark_field = None;
                                }
                                Save => {
                                    app.save_bookmark();
                                    app.current_screen = CurrentScreen::Main;
                                    app.current_new_bookmark_field = None;
                                }

                                DownloadCopy => {
                                    app.bookmark_input.download_copy =
                                        !app.bookmark_input.download_copy;
                                }

                                _ => {}
                            }
                        }
                    }

                    KeyCode::Backspace => {
                        use CurrentNewBookmarkField::*;
                        if let Some(field) = &app.current_new_bookmark_field {
                            match field {
                                Name => {
                                    app.bookmark_input.name.pop();
                                }
                                Url => {
                                    app.bookmark_input.url.pop();
                                }
                                Author => {
                                    app.bookmark_input.author.pop();
                                }
                                Title => {
                                    app.bookmark_input.title.pop();
                                }
                                DateYear => {
                                    app.bookmark_input.date_year.pop();
                                }
                                DateMonth => {
                                    app.bookmark_input.date_month.pop();
                                }
                                DateDay => {
                                    app.bookmark_input.date_day.pop();
                                }
                                DateAccessedYear => {
                                    app.bookmark_input.date_accessed_year.pop();
                                }
                                DateAccessedMonth => {
                                    app.bookmark_input.date_accessed_month.pop();
                                }
                                DateAccessedDay => {
                                    app.bookmark_input.date_accessed_day.pop();
                                }
                                _ => {}
                            }
                        }
                    }

                    KeyCode::Esc => {
                        app.current_screen = CurrentScreen::Main;
                        app.current_new_bookmark_field = None;
                    }

                    KeyCode::Tab => {
                        if let Some(field) = &app.current_new_bookmark_field {
                            app.current_new_bookmark_field = Some(field.next_field());
                        }
                    }
                    KeyCode::BackTab => {
                        if let Some(field) = &app.current_new_bookmark_field {
                            app.current_new_bookmark_field = Some(field.prev_field());
                        }
                    }

                    KeyCode::Down => {
                        if let Some(field) = &app.current_new_bookmark_field {
                            app.current_new_bookmark_field = Some(field.change_field_down());
                        }
                    }
                    KeyCode::Up => {
                        if let Some(field) = &app.current_new_bookmark_field {
                            app.current_new_bookmark_field = Some(field.change_field_up());
                        }
                    }
                    KeyCode::Right => {
                        if let Some(field) = &app.current_new_bookmark_field {
                            app.current_new_bookmark_field = Some(field.change_field_right());
                        }
                    }
                    KeyCode::Left => {
                        if let Some(field) = &app.current_new_bookmark_field {
                            app.current_new_bookmark_field = Some(field.change_field_left());
                        }
                    }

                    KeyCode::Char('a') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        if let Some(field) = &app.current_new_bookmark_field {
                            use CurrentNewBookmarkField::*;
                            match field {
                                DateYear => {
                                    if let Ok(n) = app.bookmark_input.date_year.parse::<i32>() {
                                        app.bookmark_input.date_year =
                                            (n.saturating_add(1)).to_string();
                                    }
                                }
                                DateMonth => {
                                    if let Ok(n) = app.bookmark_input.date_month.parse::<i32>() {
                                        app.bookmark_input.date_month =
                                            (n.saturating_add(1)).to_string();
                                    }
                                }
                                DateDay => {
                                    if let Ok(n) = app.bookmark_input.date_day.parse::<i32>() {
                                        app.bookmark_input.date_day =
                                            (n.saturating_add(1)).to_string();
                                    }
                                }
                                DateAccessedYear => {
                                    if let Ok(n) =
                                        app.bookmark_input.date_accessed_year.parse::<i32>()
                                    {
                                        app.bookmark_input.date_accessed_year =
                                            (n.saturating_add(1)).to_string();
                                    }
                                }
                                DateAccessedMonth => {
                                    if let Ok(n) =
                                        app.bookmark_input.date_accessed_month.parse::<i32>()
                                    {
                                        app.bookmark_input.date_accessed_month =
                                            (n.saturating_add(1)).to_string();
                                    }
                                }
                                DateAccessedDay => {
                                    if let Ok(n) =
                                        app.bookmark_input.date_accessed_day.parse::<i32>()
                                    {
                                        app.bookmark_input.date_accessed_day =
                                            (n.saturating_add(1)).to_string();
                                    }
                                }
                                _ => {}
                            }
                        }
                    }

                    KeyCode::Char('x') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        if let Some(field) = &app.current_new_bookmark_field {
                            use CurrentNewBookmarkField::*;
                            match field {
                                DateYear => {
                                    if let Ok(n) = app.bookmark_input.date_year.parse::<i32>() {
                                        app.bookmark_input.date_year =
                                            (n.saturating_sub(1)).to_string();
                                    }
                                }
                                DateMonth => {
                                    if let Ok(n) = app.bookmark_input.date_month.parse::<i32>() {
                                        app.bookmark_input.date_month =
                                            (n.saturating_sub(1)).to_string();
                                    }
                                }
                                DateDay => {
                                    if let Ok(n) = app.bookmark_input.date_day.parse::<i32>() {
                                        app.bookmark_input.date_day =
                                            (n.saturating_sub(1)).to_string();
                                    }
                                }
                                DateAccessedYear => {
                                    if let Ok(n) =
                                        app.bookmark_input.date_accessed_year.parse::<i32>()
                                    {
                                        app.bookmark_input.date_accessed_year =
                                            (n.saturating_sub(1)).to_string();
                                    }
                                }
                                DateAccessedMonth => {
                                    if let Ok(n) =
                                        app.bookmark_input.date_accessed_month.parse::<i32>()
                                    {
                                        app.bookmark_input.date_accessed_month =
                                            (n.saturating_sub(1)).to_string();
                                    }
                                }
                                DateAccessedDay => {
                                    if let Ok(n) =
                                        app.bookmark_input.date_accessed_day.parse::<i32>()
                                    {
                                        app.bookmark_input.date_accessed_day =
                                            (n.saturating_sub(1)).to_string();
                                    }
                                }
                                _ => {}
                            }
                        }
                    }

                    KeyCode::Char(value) => {
                        if let Some(field) = &app.current_new_bookmark_field {
                            use CurrentNewBookmarkField::*;
                            match field {
                                Name => {
                                    app.bookmark_input.name.push(value);
                                }
                                Url => {
                                    app.bookmark_input.url.push(value);
                                }
                                Author => {
                                    app.bookmark_input.author.push(value);
                                }
                                Title => {
                                    app.bookmark_input.title.push(value);
                                }
                                DateYear if value.is_ascii_digit() => {
                                    app.bookmark_input.date_year.push(value);
                                }
                                DateMonth if value.is_ascii_digit() => {
                                    app.bookmark_input.date_month.push(value);
                                }
                                DateDay if value.is_ascii_digit() => {
                                    app.bookmark_input.date_day.push(value);
                                }
                                DateAccessedYear if value.is_ascii_digit() => {
                                    app.bookmark_input.date_accessed_year.push(value);
                                }
                                DateAccessedMonth if value.is_ascii_digit() => {
                                    app.bookmark_input.date_accessed_month.push(value);
                                }
                                DateAccessedDay if value.is_ascii_digit() => {
                                    app.bookmark_input.date_accessed_day.push(value);
                                }
                                _ => {}
                            }
                        }
                    }

                    _ => {}
                },

                _ => {}
            }
        }
    }
}

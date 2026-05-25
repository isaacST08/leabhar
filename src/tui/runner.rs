use std::{io, path, path::PathBuf};

use crossterm::event::MouseEventKind;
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

use color_eyre::{Result, eyre::eyre};

use crate::tui::{
    app::{App, ColumnResizer, CurrentNewBookmarkField, CurrentScreen},
    ui::ui,
};

pub fn run_tui() -> Result<()> {
    // Determine Leabhar project path.
    let proj_path = get_proj_path()?;

    // Setup terminal.
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app.
    let mut app = App::new(&proj_path)?;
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

fn get_proj_path() -> Result<PathBuf> {
    let mut proj_path = path::absolute(path::PathBuf::from("."))?;
    while !proj_path.join(".leabhar").is_dir() {
        match proj_path.parent() {
            Some(proj_path_parent) => proj_path = proj_path_parent.to_path_buf(),
            None => {
                Err(eyre!("Leabhar project not initalized"))?;
                // println!("Leabhar project not initalized. Create one here? [Y/n]");
            }
        }
    }

    Ok(proj_path.join(".leabhar"))
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> io::Result<bool>
where
    io::Error: From<B::Error>,
{
    loop {
        terminal.draw(|frame| ui(frame, app))?;

        // if let Event::Key(key) = event::read()? {
        match event::read()? {
            Event::Key(key) => {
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
                        KeyCode::Char('j') | KeyCode::Down => {
                            app.bookmarks_table_state.select_next()
                        }
                        KeyCode::Char('k') | KeyCode::Up => {
                            app.bookmarks_table_state.select_previous()
                        }
                        KeyCode::Char('l') | KeyCode::Right => {
                            app.bookmarks_table_state.select_next_column()
                        }
                        KeyCode::Char('h') | KeyCode::Left => {
                            app.bookmarks_table_state.select_previous_column()
                        }
                        KeyCode::Enter if let Some(row) = app.bookmarks_table_state.selected() => {
                            app.current_screen = CurrentScreen::Editing;
                            if let Some(sel_bk) = app.bookmarks.get(row) {
                                app.bookmark_input = sel_bk.to_bookmark_buf();
                            }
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

                    CurrentScreen::NewDocument if key.kind == KeyEventKind::Press => match key.code
                    {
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
                                        if let Ok(n) = app.bookmark_input.date_month.parse::<i32>()
                                        {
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
                                        if let Ok(n) = app.bookmark_input.date_month.parse::<i32>()
                                        {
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

                    CurrentScreen::Editing if key.kind == KeyEventKind::Press => match key.code {
                        KeyCode::Enter => {
                            if let Some(row) = app.bookmarks_table_state.selected()
                                && let Some(sel_bk) = app.bookmarks.get_mut(row)
                            {
                                let mut new_bookmark = app.bookmark_input.to_bookmark();
                                _ = app
                                    .bookmark_db
                                    .update_bookmark(sel_bk.name.clone(), &mut new_bookmark)
                                    .unwrap();
                                *sel_bk = new_bookmark;
                            }

                            app.current_screen = CurrentScreen::Main;
                        }

                        KeyCode::Esc => {
                            app.current_screen = CurrentScreen::Main;
                        }

                        KeyCode::Backspace
                            if let Some(column) = app.bookmarks_table_state.selected_column() =>
                        {
                            match column {
                                // Name
                                0 => {
                                    app.bookmark_input.name.pop();
                                }
                                // Url
                                1 => {
                                    app.bookmark_input.url.pop();
                                }
                                // Author
                                2 => {
                                    app.bookmark_input.author.pop();
                                }
                                // Title
                                3 => {
                                    app.bookmark_input.title.pop();
                                }
                                // Date
                                4 => {
                                    if app.bookmark_input.date_day.len() > 0 {
                                        app.bookmark_input.date_day.pop();
                                    } else if app.bookmark_input.date_month.len() > 0 {
                                        app.bookmark_input.date_month.pop();
                                    } else if app.bookmark_input.date_year.len() > 0 {
                                        app.bookmark_input.date_year.pop();
                                    }
                                }
                                // Date Accessed
                                5 => {
                                    if app.bookmark_input.date_accessed_day.len() > 0 {
                                        app.bookmark_input.date_accessed_day.pop();
                                    } else if app.bookmark_input.date_accessed_month.len() > 0 {
                                        app.bookmark_input.date_accessed_month.pop();
                                    } else if app.bookmark_input.date_accessed_year.len() > 0 {
                                        app.bookmark_input.date_accessed_year.pop();
                                    }
                                }
                                _ => {}
                            }
                        }

                        // KeyCode::Esc => {
                        //     app.current_screen = CurrentScreen::Main;
                        //     app.current_new_bookmark_field = None;
                        // }

                        // KeyCode::Tab => {
                        //     if let Some(field) = &app.current_new_bookmark_field {
                        //         app.current_new_bookmark_field = Some(field.next_field());
                        //     }
                        // }
                        // KeyCode::BackTab => {
                        //     if let Some(field) = &app.current_new_bookmark_field {
                        //         app.current_new_bookmark_field = Some(field.prev_field());
                        //     }
                        // }

                        // KeyCode::Down => {
                        //     if let Some(field) = &app.current_new_bookmark_field {
                        //         app.current_new_bookmark_field = Some(field.change_field_down());
                        //     }
                        // }
                        // KeyCode::Up => {
                        //     if let Some(field) = &app.current_new_bookmark_field {
                        //         app.current_new_bookmark_field = Some(field.change_field_up());
                        //     }
                        // }
                        // KeyCode::Right => {
                        //     if let Some(field) = &app.current_new_bookmark_field {
                        //         app.current_new_bookmark_field = Some(field.change_field_right());
                        //     }
                        // }
                        // KeyCode::Left => {
                        //     if let Some(field) = &app.current_new_bookmark_field {
                        //         app.current_new_bookmark_field = Some(field.change_field_left());
                        //     }
                        // }

                        // KeyCode::Char('a') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        //     if let Some(field) = &app.current_new_bookmark_field {
                        //         use CurrentNewBookmarkField::*;
                        //         match field {
                        //             DateYear => {
                        //                 if let Ok(n) = app.bookmark_input.date_year.parse::<i32>() {
                        //                     app.bookmark_input.date_year =
                        //                         (n.saturating_add(1)).to_string();
                        //                 }
                        //             }
                        //             DateMonth => {
                        //                 if let Ok(n) = app.bookmark_input.date_month.parse::<i32>()
                        //                 {
                        //                     app.bookmark_input.date_month =
                        //                         (n.saturating_add(1)).to_string();
                        //                 }
                        //             }
                        //             DateDay => {
                        //                 if let Ok(n) = app.bookmark_input.date_day.parse::<i32>() {
                        //                     app.bookmark_input.date_day =
                        //                         (n.saturating_add(1)).to_string();
                        //                 }
                        //             }
                        //             DateAccessedYear => {
                        //                 if let Ok(n) =
                        //                     app.bookmark_input.date_accessed_year.parse::<i32>()
                        //                 {
                        //                     app.bookmark_input.date_accessed_year =
                        //                         (n.saturating_add(1)).to_string();
                        //                 }
                        //             }
                        //             DateAccessedMonth => {
                        //                 if let Ok(n) =
                        //                     app.bookmark_input.date_accessed_month.parse::<i32>()
                        //                 {
                        //                     app.bookmark_input.date_accessed_month =
                        //                         (n.saturating_add(1)).to_string();
                        //                 }
                        //             }
                        //             DateAccessedDay => {
                        //                 if let Ok(n) =
                        //                     app.bookmark_input.date_accessed_day.parse::<i32>()
                        //                 {
                        //                     app.bookmark_input.date_accessed_day =
                        //                         (n.saturating_add(1)).to_string();
                        //                 }
                        //             }
                        //             _ => {}
                        //         }
                        //     }
                        // }

                        // KeyCode::Char('x') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        //     if let Some(field) = &app.current_new_bookmark_field {
                        //         use CurrentNewBookmarkField::*;
                        //         match field {
                        //             DateYear => {
                        //                 if let Ok(n) = app.bookmark_input.date_year.parse::<i32>() {
                        //                     app.bookmark_input.date_year =
                        //                         (n.saturating_sub(1)).to_string();
                        //                 }
                        //             }
                        //             DateMonth => {
                        //                 if let Ok(n) = app.bookmark_input.date_month.parse::<i32>()
                        //                 {
                        //                     app.bookmark_input.date_month =
                        //                         (n.saturating_sub(1)).to_string();
                        //                 }
                        //             }
                        //             DateDay => {
                        //                 if let Ok(n) = app.bookmark_input.date_day.parse::<i32>() {
                        //                     app.bookmark_input.date_day =
                        //                         (n.saturating_sub(1)).to_string();
                        //                 }
                        //             }
                        //             DateAccessedYear => {
                        //                 if let Ok(n) =
                        //                     app.bookmark_input.date_accessed_year.parse::<i32>()
                        //                 {
                        //                     app.bookmark_input.date_accessed_year =
                        //                         (n.saturating_sub(1)).to_string();
                        //                 }
                        //             }
                        //             DateAccessedMonth => {
                        //                 if let Ok(n) =
                        //                     app.bookmark_input.date_accessed_month.parse::<i32>()
                        //                 {
                        //                     app.bookmark_input.date_accessed_month =
                        //                         (n.saturating_sub(1)).to_string();
                        //                 }
                        //             }
                        //             DateAccessedDay => {
                        //                 if let Ok(n) =
                        //                     app.bookmark_input.date_accessed_day.parse::<i32>()
                        //                 {
                        //                     app.bookmark_input.date_accessed_day =
                        //                         (n.saturating_sub(1)).to_string();
                        //                 }
                        //             }
                        //             _ => {}
                        //         }
                        //     }
                        // }
                        KeyCode::Char(value)
                            if let Some(column) = app.bookmarks_table_state.selected_column() =>
                        {
                            match column {
                                // Name
                                0 => {
                                    app.bookmark_input.name.push(value);
                                }
                                // Url
                                1 => {
                                    app.bookmark_input.url.push(value);
                                }
                                // Author
                                2 => {
                                    app.bookmark_input.author.push(value);
                                }
                                // Title
                                3 => {
                                    app.bookmark_input.title.push(value);
                                }
                                // Date
                                4 => {
                                    if app.bookmark_input.date_year.len() < 4 {
                                        app.bookmark_input.date_year.push(value);
                                    } else if app.bookmark_input.date_month.len() < 2 {
                                        app.bookmark_input.date_month.push(value);
                                    } else if app.bookmark_input.date_day.len() < 2 {
                                        app.bookmark_input.date_day.push(value);
                                    }
                                }
                                // Date Accessed
                                5 => {
                                    if app.bookmark_input.date_accessed_year.len() < 4 {
                                        app.bookmark_input.date_accessed_year.push(value);
                                    } else if app.bookmark_input.date_accessed_month.len() < 2 {
                                        app.bookmark_input.date_accessed_month.push(value);
                                    } else if app.bookmark_input.date_accessed_day.len() < 2 {
                                        app.bookmark_input.date_accessed_day.push(value);
                                    }
                                }
                                _ => {}
                            }
                        }
                        //     if let Some(field) = &app.current_new_bookmark_field {
                        //         use CurrentNewBookmarkField::*;
                        //         match field {
                        //             Name => {
                        //                 app.bookmark_input.name.push(value);
                        //             }
                        //             Url => {
                        //                 app.bookmark_input.url.push(value);
                        //             }
                        //             Author => {
                        //                 app.bookmark_input.author.push(value);
                        //             }
                        //             Title => {
                        //                 app.bookmark_input.title.push(value);
                        //             }
                        //             DateYear if value.is_ascii_digit() => {
                        //                 app.bookmark_input.date_year.push(value);
                        //             }
                        //             DateMonth if value.is_ascii_digit() => {
                        //                 app.bookmark_input.date_month.push(value);
                        //             }
                        //             DateDay if value.is_ascii_digit() => {
                        //                 app.bookmark_input.date_day.push(value);
                        //             }
                        //             DateAccessedYear if value.is_ascii_digit() => {
                        //                 app.bookmark_input.date_accessed_year.push(value);
                        //             }
                        //             DateAccessedMonth if value.is_ascii_digit() => {
                        //                 app.bookmark_input.date_accessed_month.push(value);
                        //             }
                        //             DateAccessedDay if value.is_ascii_digit() => {
                        //                 app.bookmark_input.date_accessed_day.push(value);
                        //             }
                        //             _ => {}
                        //         }
                        //     }
                        // }
                        _ => {}
                    },

                    _ => {}
                }
            }
            Event::Mouse(mouse) => {
                match app.current_screen {
                    CurrentScreen::Main => {
                        match mouse.kind {
                            MouseEventKind::Down(_) => {
                                // Detect if click is near a column boundary.
                                // let total_width: u16 = app.table_column_widths.iter().sum();
                                let mut offset = 1;
                                for i in 0..app.table_column_widths.len() - 1 {
                                    offset += app.table_column_widths[i] + 1;
                                    // 3-cell wide hitbox around the border.
                                    if (offset - 1..=offset + 1).contains(&mouse.column) {
                                        app.table_column_resizer = Some(ColumnResizer {
                                            col_index: i,
                                            start_x: mouse.column,
                                            initial_width: app.table_column_widths[i],
                                        });
                                        break;
                                    }
                                }
                            }
                            MouseEventKind::Drag(_) => {
                                if let Some(ref mut resizer) = app.table_column_resizer {
                                    let delta = mouse.column as i32 - resizer.start_x as i32;
                                    let new_width =
                                        (resizer.initial_width as i32 + delta).max(5) as u16; // Min width 5.
                                    app.table_column_widths[resizer.col_index] = new_width;
                                }
                            }
                            MouseEventKind::Up(_) => {
                                app.table_column_resizer = None;
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

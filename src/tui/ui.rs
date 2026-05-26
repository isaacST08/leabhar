use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Row, Table, Wrap},
};

use crate::tui::app::{App, CurrentNewBookmarkField, CurrentScreen};

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    // Cut the given rectangle into three vertical pieces
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    // Then cut the middle vertical piece into three width-wise pieces
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1] // Return the middle chunk
}

pub fn ui(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
        ])
        .split(frame.area());

    // ----- TITLE -----

    let title_block = Block::default()
        .borders(Borders::ALL)
        .style(Style::default());

    let title = Paragraph::new(Text::styled("Leabhar", Style::default().fg(Color::Green)))
        .block(title_block);

    frame.render_widget(title, chunks[0]);

    // ----- BOOKMARKS LIST -----

    // let mut list_items = Vec::<ListItem>::new();
    //
    // for bookmark in &app.bookmarks {
    //     list_items.push(ListItem::new(Line::from(Span::styled(
    //         format!("{: <25} : {}", bookmark.name, bookmark.url),
    //         Style::default().fg(Color::Yellow),
    //     ))));
    // }
    //
    // let list = List::new(list_items);
    //
    // frame.render_widget(list, chunks[1]);

    let header = Row::new([
        "Name",
        "URL",
        "Author",
        "Title",
        "Date",
        "Date Accessed",
        "Download",
    ])
    .style(Style::new().bold())
    .bottom_margin(1);

    let mut rows = Vec::<Row>::new();
    let mut y = 0;
    for bookmark in &app.bookmarks {
        match app.current_screen {
            CurrentScreen::Editing
                if let Some(row) = app.bookmarks_table_state.selected()
                    && row == y =>
            {
                rows.push(Row::new([
                    app.bookmark_input.name.clone(),
                    app.bookmark_input.url.clone(),
                    app.bookmark_input.author.clone(),
                    app.bookmark_input.title.clone(),
                    format!(
                        "{:Y<4}-{:M<2}-{:D<2}",
                        app.bookmark_input.date_year.clone(),
                        app.bookmark_input.date_month.clone(),
                        app.bookmark_input.date_day.clone()
                    ),
                    format!(
                        "{:Y<4}-{:M<2}-{:D<2}",
                        app.bookmark_input.date_accessed_year.clone(),
                        app.bookmark_input.date_accessed_month.clone(),
                        app.bookmark_input.date_accessed_day.clone()
                    ),
                    format!("{}", app.bookmark_input.download_copy),
                ]));
            }
            _ => {
                rows.push(Row::new([
                    bookmark.name.clone(),
                    bookmark.url.clone(),
                    if let Some(author) = &bookmark.author {
                        author.clone()
                    } else {
                        "".to_string()
                    },
                    if let Some(title) = &bookmark.title {
                        title.clone()
                    } else {
                        "".to_string()
                    },
                    if let Some(date) = &bookmark.date {
                        date.clone()
                    } else {
                        "".to_string()
                    },
                    if let Some(date_accessed) = &bookmark.date_accessed {
                        date_accessed.clone()
                    } else {
                        "".to_string()
                    },
                    format!("{}", bookmark.download_copy),
                ]));
            }
        }
        y += 1;
    }

    // let rows = [
    //     Row::new(["Eggplant", "1 medium", "25 kcal, 6g carbs, 1g protein"]),
    //     Row::new(["Tomato", "2 large", "44 kcal, 10g carbs, 2g protein"]),
    //     Row::new(["Zucchini", "1 medium", "33 kcal, 7g carbs, 2g protein"]),
    //     Row::new(["Bell Pepper", "1 medium", "24 kcal, 6g carbs, 1g protein"]),
    //     Row::new(["Garlic", "2 cloves", "9 kcal, 2g carbs, 0.4g protein"]),
    // ];
    // let footer = Row::new([
    //     "Ratatouille Recipe",
    //     "",
    //     "135 kcal, 31g carbs, 6.4g protein",
    // ]);
    // let widths = [
    //     Constraint::Percentage(15),
    //     Constraint::Percentage(15),
    //     Constraint::Percentage(15),
    //     Constraint::Percentage(15),
    //     Constraint::Percentage(15),
    //     Constraint::Percentage(15),
    //     Constraint::Percentage(10),
    // ];
    let widths: Vec<Constraint> = app
        .table_column_widths
        .iter()
        .map(|&w| Constraint::Length(w))
        .collect();
    let table = Table::new(rows, widths)
        .header(header)
        .column_spacing(1)
        .style(Color::White)
        .row_highlight_style(Style::new().on_black().bold())
        .column_highlight_style(Color::Gray)
        .cell_highlight_style(Style::new().reversed().yellow())
        .highlight_symbol(" ");

    frame.render_stateful_widget(table, chunks[1], &mut app.bookmarks_table_state);

    // ----- BOTTOM BAR -----

    let current_navigation_text = vec![
        // The first half of the text
        match app.current_screen {
            CurrentScreen::Main => Span::styled("Normal Mode", Style::default().fg(Color::Green)),
            CurrentScreen::NewDocument => {
                Span::styled("Editing Mode", Style::default().fg(Color::Yellow))
            }
            CurrentScreen::Exiting => Span::styled("Exiting", Style::default().fg(Color::LightRed)),
            CurrentScreen::Editing => Span::styled("Editing", Style::default().fg(Color::Blue)),
        }
        .to_owned(),
        // A white divider bar to separate the two sections
        Span::styled(" | ", Style::default().fg(Color::White)),
        // // The final section of the text, with hints on what the user is editing
        // {
        //     if let Some(editing) = &app.currently_editing {
        //         match editing {
        //             CurrentNewBookmarkField::Key => {
        //                 Span::styled("Editing Json Key", Style::default().fg(Color::Green))
        //             }
        //             CurrentNewBookmarkField::Value => {
        //                 Span::styled("Editing Json Value", Style::default().fg(Color::LightGreen))
        //             }
        //         }
        //     } else {
        //         Span::styled("Not Editing Anything", Style::default().fg(Color::DarkGray))
        //     }
        // },
    ];

    let mode_footer = Paragraph::new(Line::from(current_navigation_text))
        .block(Block::default().borders(Borders::ALL));

    let current_keys_hint = {
        match app.current_screen {
            CurrentScreen::Main => Span::styled(
                "(q) to quit / (n) to make new bookmark / (ENTER) to edit/ (o/O) to open",
                Style::default().fg(Color::Red),
            ),
            CurrentScreen::NewDocument => Span::styled(
                "(ESC) to cancel/(Tab) to switch boxes/enter to complete",
                Style::default().fg(Color::Red),
            ),
            CurrentScreen::Exiting => Span::styled(
                "(q) to quit / (e) to make new pair",
                Style::default().fg(Color::Red),
            ),
            CurrentScreen::Editing => {
                Span::styled("(ENTER) to finish editing", Style::default().fg(Color::Red))
            }
        }
    };

    let key_notes_footer =
        Paragraph::new(Line::from(current_keys_hint)).block(Block::default().borders(Borders::ALL));

    let footer_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[2]);

    frame.render_widget(mode_footer, footer_chunks[0]);
    frame.render_widget(key_notes_footer, footer_chunks[1]);

    // ----- NEW BOOKMARK POPUP -----

    if let Some(field) = &app.current_new_bookmark_field {
        // -- Popup Panel --
        let popup_block = Block::default()
            .title("Make a new Bookmark")
            .borders(Borders::ALL)
            .style(Style::default().bg(Color::DarkGray));

        let area = centered_rect(60, 60, frame.area());
        frame.render_widget(popup_block, area);

        let popup_chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([Constraint::Min(1), Constraint::Length(3)])
            .split(area);

        // Field styles.
        let active_style = Style::default().bg(Color::LightYellow).fg(Color::Black);
        let regular_style = Style::default();

        // -- Save/Cancel Buttons --

        let footer_button_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(popup_chunks[1]);

        // Cancel button.
        let cancel_button = Paragraph::new(Line::from(Span::styled(
            "<Cancel>",
            if *field == CurrentNewBookmarkField::Cancel {
                active_style
            } else {
                regular_style
            },
        )))
        .block(Block::default());

        // Save button.
        let save_button = Paragraph::new(Line::from(Span::styled(
            "<Save>",
            if *field == CurrentNewBookmarkField::Save {
                active_style
            } else {
                regular_style
            },
        )))
        .block(Block::default());

        frame.render_widget(cancel_button, footer_button_chunks[0]);
        frame.render_widget(save_button, footer_button_chunks[1]);

        // -- Bookmark Fields --

        // let fields_chunks = Layout::default()
        //     .direction(Direction::Vertical)
        //     .constraints([
        //         Constraint::Length(1),
        //         Constraint::Length(1),
        //         Constraint::Length(1),
        //         Constraint::Length(1),
        //         Constraint::Length(1),
        //         Constraint::Length(1),
        //         Constraint::Length(1),
        //         Constraint::Length(1),
        //         Constraint::Length(1),
        //         Constraint::Length(1),
        //     ])
        //     .split(popup_chunks[0]);
        //
        // let name_field_chunks = Layout::default()
        //     .direction(Direction::Horizontal)
        //     .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        //     .split(fields_chunks[0]);
        // let name_field_title = Paragraph::new(Text::styled("Name:", Style::default().bold()))
        //     .block(Block::default());
        // frame.render_widget(name_field_title, name_field_chunks[0]);

        let mut list_items = Vec::<ListItem>::new();

        list_items.push(ListItem::new(Line::from(vec![
            Span::styled("Name: ", regular_style),
            Span::styled(
                format!("{: >1}", app.bookmark_input.name.clone()),
                if *field == CurrentNewBookmarkField::Name {
                    active_style
                } else {
                    regular_style
                },
            ),
        ])));

        list_items.push(ListItem::new(Line::from(vec![
            Span::styled("URL: ", regular_style),
            Span::styled(
                format!("{: >1}", app.bookmark_input.url.clone()),
                if *field == CurrentNewBookmarkField::Url {
                    active_style
                } else {
                    regular_style
                },
            ),
        ])));

        list_items.push(ListItem::new(Line::from(vec![
            Span::styled("Author: ", regular_style),
            Span::styled(
                format!("{: >1}", app.bookmark_input.author.clone()),
                if *field == CurrentNewBookmarkField::Author {
                    active_style
                } else {
                    regular_style
                },
            ),
        ])));

        list_items.push(ListItem::new(Line::from(vec![
            Span::styled("Title: ", regular_style),
            Span::styled(
                format!("{: >1}", app.bookmark_input.title.clone()),
                if *field == CurrentNewBookmarkField::Title {
                    active_style
                } else {
                    regular_style
                },
            ),
        ])));

        list_items.push(ListItem::new(Line::from(vec![
            Span::styled("Date: ", regular_style),
            {
                let base_style = if *field == CurrentNewBookmarkField::DateYear {
                    active_style
                } else {
                    regular_style
                };

                if let Ok(n) = app.bookmark_input.date_year.parse::<i32>() {
                    Span::styled(format!("{}", n), base_style)
                } else {
                    Span::styled("YYYY", base_style.fg(Color::Gray))
                }
            },
            Span::styled("-", regular_style),
            {
                let base_style = if *field == CurrentNewBookmarkField::DateMonth {
                    active_style
                } else {
                    regular_style
                };

                if let Ok(n) = app.bookmark_input.date_month.parse::<i32>() {
                    Span::styled(format!("{}", n), base_style)
                } else {
                    Span::styled("MM", base_style.fg(Color::Gray))
                }
            },
            Span::styled("-", regular_style),
            {
                let base_style = if *field == CurrentNewBookmarkField::DateDay {
                    active_style
                } else {
                    regular_style
                };

                if let Ok(n) = app.bookmark_input.date_day.parse::<i32>() {
                    Span::styled(format!("{}", n), base_style)
                } else {
                    Span::styled("DD", base_style.fg(Color::Gray))
                }
            },
        ])));

        list_items.push(ListItem::new(Line::from(vec![
            Span::styled("Date Accessed: ", regular_style),
            {
                let base_style = if *field == CurrentNewBookmarkField::DateAccessedYear {
                    active_style
                } else {
                    regular_style
                };

                if let Ok(n) = app.bookmark_input.date_accessed_year.parse::<i32>() {
                    Span::styled(format!("{}", n), base_style)
                } else {
                    Span::styled("YYYY", base_style.fg(Color::Gray))
                }
            },
            Span::styled("-", regular_style),
            {
                let base_style = if *field == CurrentNewBookmarkField::DateAccessedMonth {
                    active_style
                } else {
                    regular_style
                };

                if let Ok(n) = app.bookmark_input.date_accessed_month.parse::<i32>() {
                    Span::styled(format!("{}", n), base_style)
                } else {
                    Span::styled("MM", base_style.fg(Color::Gray))
                }
            },
            Span::styled("-", regular_style),
            {
                let base_style = if *field == CurrentNewBookmarkField::DateAccessedDay {
                    active_style
                } else {
                    regular_style
                };

                if let Ok(n) = app.bookmark_input.date_accessed_day.parse::<i32>() {
                    Span::styled(format!("{}", n), base_style)
                } else {
                    Span::styled("DD", base_style.fg(Color::Gray))
                }
            },
        ])));

        list_items.push(ListItem::new(Line::from(vec![
            Span::styled("Download Copy: ", regular_style),
            Span::styled(
                if app.bookmark_input.download_copy {
                    "󰱒"
                } else {
                    ""
                },
                if *field == CurrentNewBookmarkField::DownloadCopy {
                    active_style
                } else {
                    regular_style
                },
            ),
        ])));

        let list = List::new(list_items);

        frame.render_widget(list, popup_chunks[0]);
    }

    // ----- EXIT POPUP -----

    if let CurrentScreen::Exiting = app.current_screen {
        frame.render_widget(Clear, frame.area()); //this clears the entire screen and anything already drawn
        let popup_block = Block::default()
            .title("Y/N")
            .borders(Borders::NONE)
            .style(Style::default().bg(Color::DarkGray));

        let exit_text = Text::styled(
            "Would you like to output the bookmarks? (y/n)",
            Style::default().fg(Color::Red),
        );
        // the `trim: false` will stop the text from being cut off when over the edge of the block
        let exit_paragraph = Paragraph::new(exit_text)
            .block(popup_block)
            .wrap(Wrap { trim: false });

        let area = centered_rect(60, 25, frame.area());
        frame.render_widget(exit_paragraph, area);
    }
}

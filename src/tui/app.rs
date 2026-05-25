use color_eyre::{
    Result,
    eyre::{WrapErr, bail, eyre},
};
use std::path::PathBuf;

use ratatui::widgets::TableState;
use rusqlite::Connection;

use crate::bookmark_db::{Bookmark, BookmarkBuf, BookmarkDB};

#[derive(Debug, Default)]
pub enum CurrentScreen {
    #[default]
    Main,
    NewDocument,
    // NewDocumentExtra,
    Exiting,
    Editing,
    // ErrorPopup,
}

#[derive(Debug, Default, PartialEq, Clone)]
pub enum CurrentNewBookmarkField {
    #[default]
    Name,
    Url,
    Author,
    Title,
    DateYear,
    DateMonth,
    DateDay,
    DateAccessedYear,
    DateAccessedMonth,
    DateAccessedDay,
    DownloadCopy,
    Cancel,
    Save,
}

impl CurrentNewBookmarkField {
    pub fn next_field(&self) -> CurrentNewBookmarkField {
        use CurrentNewBookmarkField::*;
        match self {
            Name => Url,
            Url => Author,
            Author => Title,
            Title => DateYear,
            DateYear => DateMonth,
            DateMonth => DateDay,
            DateDay => DateAccessedYear,
            DateAccessedYear => DateAccessedMonth,
            DateAccessedMonth => DateAccessedDay,
            DateAccessedDay => DownloadCopy,
            DownloadCopy | Cancel | Save => Name,
        }
    }

    pub fn prev_field(&self) -> CurrentNewBookmarkField {
        use CurrentNewBookmarkField::*;
        match self {
            Name | Cancel | Save => DownloadCopy,
            Url => Name,
            Author => Url,
            Title => Author,
            DateYear => Title,
            DateMonth => DateYear,
            DateDay => DateMonth,
            DateAccessedYear => DateDay,
            DateAccessedMonth => DateAccessedYear,
            DateAccessedDay => DateAccessedMonth,
            DownloadCopy => DateAccessedDay,
        }
    }

    pub fn change_field_down(&self) -> CurrentNewBookmarkField {
        use CurrentNewBookmarkField::*;
        match self {
            Name => Url,
            Url => Author,
            Author => Title,
            Title => DateYear,
            DateYear => DateAccessedYear,
            DateMonth => DateAccessedMonth,
            DateDay => DateAccessedDay,
            DateAccessedYear | DateAccessedMonth | DateAccessedDay => DownloadCopy,
            DownloadCopy => Save,
            Cancel | Save => Name,
        }
    }

    pub fn change_field_up(&self) -> CurrentNewBookmarkField {
        use CurrentNewBookmarkField::*;
        match self {
            Name => Save,
            Url => Name,
            Author => Url,
            Title => Author,
            DateYear | DateMonth | DateDay => Title,
            DateAccessedYear => DateYear,
            DateAccessedMonth => DateMonth,
            DateAccessedDay => DateDay,
            DownloadCopy => DateAccessedYear,
            Cancel | Save => DownloadCopy,
        }
    }

    pub fn change_field_right(&self) -> CurrentNewBookmarkField {
        use CurrentNewBookmarkField::*;
        match self {
            DateYear => DateMonth,
            DateMonth => DateDay,
            DateDay => DateYear,
            DateAccessedYear => DateAccessedMonth,
            DateAccessedMonth => DateAccessedDay,
            DateAccessedDay => DateAccessedYear,

            Cancel => Save,
            Save => Cancel,

            _ => self.clone(),
        }
    }

    pub fn change_field_left(&self) -> CurrentNewBookmarkField {
        use CurrentNewBookmarkField::*;
        match self {
            DateDay => DateMonth,
            DateMonth => DateYear,
            DateYear => DateDay,
            DateAccessedDay => DateAccessedMonth,
            DateAccessedMonth => DateAccessedYear,
            DateAccessedYear => DateAccessedDay,

            Save => Cancel,
            Cancel => Save,

            _ => self.clone(),
        }
    }
}

// pub enum Direction {
//     Up,
//     Right,
//     Down,
//     Left,
// }

#[derive(Debug, Default, Copy, Clone)]
pub struct ColumnResizer {
    pub col_index: usize,
    pub start_x: u16,
    pub initial_width: u16,
}

#[derive(Debug, Default)]
pub struct App {
    pub value_input: String,
    pub bookmark_input: BookmarkBuf,
    pub bookmarks: Vec<Bookmark>,
    pub current_screen: CurrentScreen,
    pub current_new_bookmark_field: Option<CurrentNewBookmarkField>,
    pub bookmarks_table_state: TableState,
    pub bookmark_db: BookmarkDB,
    pub table_column_widths: Vec<u16>,
    pub table_column_resizer: Option<ColumnResizer>,
}

impl App {
    pub fn new(proj_path: &PathBuf) -> Result<App> {
        let bookmark_db = BookmarkDB::new(proj_path)?;

        Ok(App {
            value_input: String::new(),
            bookmark_input: BookmarkBuf::new(),
            bookmarks: bookmark_db.get_bookmarks()?,
            current_screen: CurrentScreen::default(),
            current_new_bookmark_field: None,
            bookmarks_table_state: TableState::default()
                .with_selected_cell(Some((0, 0)))
                .with_selected_column(Some(0)),
            bookmark_db,
            table_column_widths: vec![15, 15, 15, 15, 10, 13, 8],
            ..Default::default()
        })
    }

    pub fn save_bookmark(&mut self) {
        let mut bk = self.bookmark_input.to_bookmark();
        // TODO: Add error pop-up on save failure.
        let ab_res = self.bookmark_db.add_bookmark(&mut bk).unwrap();
        println!("Add bookmark result: {}", ab_res);
        if let Ok(bks) = self.bookmark_db.get_bookmarks() {
            self.bookmarks = bks;
            println!("Bookmarks updated");
        } else {
            self.bookmarks.push(bk);
            println!("Bookmarks update failed, just adding new to buffer");
        }

        self.value_input = String::new();
        self.current_new_bookmark_field = None;
    }

    // pub fn next_field(&mut self) {
    //     if let Some(field) = &
    //
    //
    // }

    // pub fn toggle_editing(&mut self) {
    //     if let Some(edit_mode) = &self.current_new_bookmark_field {
    //         match edit_mode {
    //             CurrentNewBookmarkField::Name => self.current_new_bookmark_field = Some(Cu
    //         };
    //     }
    // }

    pub fn print_bookmarks(&self) {
        for bk in &self.bookmarks {
            println!("Name: {}, URL: {}", bk.name, bk.url);
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.bookmark_db.close();
    }
}

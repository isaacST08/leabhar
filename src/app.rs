use ratatui::widgets::TableState;

#[derive(Debug, Default)]
pub enum CurrentScreen {
    #[default]
    Main,
    NewDocument,
    // NewDocumentExtra,
    Exiting,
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

#[derive(Debug, Default, Clone)]
pub struct Bookmark {
    pub name: String,
    pub url: String,
    pub author: String,
    pub title: String,
    pub date_year: String,
    pub date_month: String,
    pub date_day: String,
    pub date_accessed_year: String,
    pub date_accessed_month: String,
    pub date_accessed_day: String,
    pub download_copy: bool,
}

impl Bookmark {
    pub fn new() -> Bookmark {
        Bookmark {
            name: String::new(),
            url: String::new(),
            author: String::new(),
            title: String::new(),
            date_year: String::new(),
            date_month: String::new(),
            date_day: String::new(),
            date_accessed_year: String::new(),
            date_accessed_month: String::new(),
            date_accessed_day: String::new(),
            download_copy: false,
        }
    }

    // pub fn clone(&self) -> Bookmark {
    //     Bookmark {
    //         name: self.name.clone(),
    //         url: self.url.clone(),
    //         author: self.author.clone(),
    //         title: self.title.clone(),
    //         date: self.date.clone(),
    //         date_accessed: self.date_accessed.clone(),
    //         download_copy: self.download_copy.clone(),
    //     }
    // }
}

// pub enum Direction {
//     Up,
//     Right,
//     Down,
//     Left,
// }

#[derive(Debug, Default)]
pub struct App {
    pub value_input: String,
    pub bookmark_input: Bookmark,
    pub bookmarks: Vec<Bookmark>,
    pub current_screen: CurrentScreen,
    pub current_new_bookmark_field: Option<CurrentNewBookmarkField>,
    pub bookmarks_table_state: TableState,
}

impl App {
    pub fn new() -> App {
        App {
            value_input: String::new(),
            bookmark_input: Bookmark::new(),
            bookmarks: Vec::new(),
            current_screen: CurrentScreen::default(),
            current_new_bookmark_field: None,
            bookmarks_table_state: TableState::default()
                .with_selected_cell(Some((0, 0)))
                .with_selected_column(Some(0)),
        }
    }

    pub fn save_bookmark(&mut self) {
        self.bookmarks.push(self.bookmark_input.clone());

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

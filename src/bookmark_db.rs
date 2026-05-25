use color_eyre::{
    Result,
    eyre::eyre,
    eyre::{WrapErr, bail},
};
use rusqlite::Connection;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Clone)]
pub struct Bookmark {
    pub name: String,
    pub url: String,
    pub author: Option<String>,
    pub title: Option<String>,
    pub date: Option<String>,
    pub date_accessed: Option<String>,
    pub download_copy: bool,
    pub download_path: Option<PathBuf>,
}

impl Bookmark {
    pub fn new() -> Bookmark {
        Bookmark {
            name: String::new(),
            url: String::new(),
            author: None,
            title: None,
            date: None,
            date_accessed: None,
            download_copy: false,
            download_path: None,
        }
    }

    pub fn to_bookmark_buf(&self) -> BookmarkBuf {
        let date = self.date.clone().unwrap_or(String::new());
        let mut date_parts = date.split('-');
        let date_acc = self.date_accessed.clone().unwrap_or(String::new());
        let mut date_acc_parts = date_acc.split('-');

        BookmarkBuf {
            name: self.name.clone(),
            url: self.url.clone(),
            author: self.author.clone().unwrap_or(String::new()),
            title: self.title.clone().unwrap_or(String::new()),
            date_year: date_parts.next().unwrap_or("").to_string(),
            date_month: date_parts.next().unwrap_or("").to_string(),
            date_day: date_parts.next().unwrap_or("").to_string(),
            date_accessed_year: date_acc_parts.next().unwrap_or("").to_string(),
            date_accessed_month: date_acc_parts.next().unwrap_or("").to_string(),
            date_accessed_day: date_acc_parts.next().unwrap_or("").to_string(),
            download_copy: self.download_copy.clone(),
            download_path: self
                .download_path
                .clone()
                .map_or_else(|| String::new(), |e| e.to_string_lossy().to_string()),
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct BookmarkBuf {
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
    pub download_path: String,
}

impl BookmarkBuf {
    pub fn new() -> BookmarkBuf {
        BookmarkBuf {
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
            download_path: String::new(),
        }
    }

    pub fn to_bookmark(&self) -> Bookmark {
        fn trimmed_optional_string(value: &String) -> Option<String> {
            if value.trim().is_empty() {
                None
            } else {
                Some(value.trim().to_string())
            }
        }

        fn format_optional_date(year: &String, month: &String, day: &String) -> Option<String> {
            let year = year.trim().to_string();
            let month = month.trim().to_string();
            let day = day.trim().to_string();

            let year_int = match year.parse::<i32>() {
                Ok(x) => x,
                Err(_) => return None,
            };
            let month_int = match month.parse::<u8>() {
                Ok(x) => x.clamp(1, 12),
                Err(_) => 1,
            };
            let day_int = match day.parse::<u8>() {
                Ok(x) => x.clamp(
                    1,
                    match month_int {
                        2 => {
                            28 + (year_int.rem_euclid(4) == 0
                                && (!year_int.rem_euclid(100) == 0
                                    || year_int.rem_euclid(400) == 0))
                                as u8
                        }
                        4 | 6 | 9 | 11 => 30,
                        _ => 31,
                    },
                ),
                Err(_) => 1,
            };

            Some(format!(
                "{:0>4}-{:0>2}-{:0>2}",
                year_int, month_int, day_int,
            ))
        }

        Bookmark {
            name: self.name.clone(),
            url: self.url.clone(),
            author: trimmed_optional_string(&self.author),
            title: trimmed_optional_string(&self.title),
            date: format_optional_date(&self.date_year, &self.date_month, &self.date_day),
            date_accessed: format_optional_date(
                &self.date_accessed_year,
                &self.date_accessed_month,
                &self.date_accessed_day,
            ),
            download_copy: self.download_copy.clone(),
            download_path: match trimmed_optional_string(&self.download_path) {
                None => None,
                Some(path_str) => Some(Path::new(&path_str).to_path_buf()),
            },
        }
    }
}

#[derive(Debug, Default)]
pub struct BookmarkDB {
    downloads_dir: PathBuf,
    db_path: PathBuf,
    conn: Option<Connection>,
}

impl BookmarkDB {
    pub fn new(proj_path: &PathBuf) -> Result<BookmarkDB> {
        let db_path = proj_path.join("bookmarks.db");
        let downloads_dir = proj_path.join("downloads");

        // Open the database file, or create a new one if it doesn't exist.
        let conn = Connection::open(&db_path)?;

        // Create the bookmarks table.
        conn.execute(
            "CREATE TABLE IF NOT EXISTS bookmarks (
                ID INTEGER PRIMARY KEY,
                name TEXT UNIQUE NOT NULL,
                url TEXT NOT NULL,
                author TEXT DEFAULT NULL,
                title TEXT DEFAULT NULL,
                date TEXT DEFAULT NULL,
                date_accessed TEXT DEFAULT CURRENT_DATE,
                download_copy INTEGER DEFAULT FALSE,
                download_path TEXT DEFAULT NULL
            )",
            [],
        )?;

        Ok(BookmarkDB {
            downloads_dir,
            db_path,
            conn: Some(conn),
        })
    }

    pub fn close(&mut self) {
        if let Some(conn) = self.conn.take()
            && let Err((conn, _)) = conn.close()
        {
            drop(conn);
        }
    }

    pub fn add_bookmark(&self, bookmark: &mut Bookmark) -> Result<bool> {
        if let Some(conn) = &self.conn {
            // If the bookmark should be downloaded, then ensure it has a path to download to.
            if bookmark.download_copy && bookmark.download_path.is_none() {
                bookmark.download_path = Some(self.downloads_dir.join(bookmark.name.clone()));
            }

            conn.execute(
                "INSERT INTO bookmarks 
                (name, url, author, title, date, date_accessed, download_copy, download_path) 
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                (
                    &bookmark.name,
                    &bookmark.url,
                    &bookmark.author,
                    &bookmark.title,
                    &bookmark.date,
                    &bookmark.date_accessed,
                    &bookmark.download_copy,
                    match &bookmark.download_path {
                        None => None,
                        Some(path) => path.to_str(),
                    },
                ),
            )?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn update_bookmark(
        &self,
        old_bookmark_name: String,
        new_bookmark: &mut Bookmark,
    ) -> Result<bool> {
        if let Some(conn) = &self.conn {
            // If the bookmark should be downloaded, then ensure it has a path to download to.
            if new_bookmark.download_copy && new_bookmark.download_path.is_none() {
                new_bookmark.download_path =
                    Some(self.downloads_dir.join(new_bookmark.name.clone()));
            }

            conn.execute(
                "UPDATE bookmarks
                SET name = ?2, url = ?3, author = ?4, title = ?5, date = ?6, date_accessed = ?7, download_copy = ?8, download_path = ?9
                WHERE name = ?1",
                (
                    &old_bookmark_name,
                    &new_bookmark.name,
                    &new_bookmark.url,
                    &new_bookmark.author,
                    &new_bookmark.title,
                    &new_bookmark.date,
                    &new_bookmark.date_accessed,
                    &new_bookmark.download_copy,
                    match &new_bookmark.download_path {
                        None => None,
                        Some(path) => path.to_str(),
                    },
                ),
            )?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn get_bookmarks(&self) -> Result<Vec<Bookmark>> {
        let mut bookmarks: Vec<Bookmark> = Vec::new();

        if let Some(conn) = &self.conn {
            let mut stmt = conn.prepare(
                "SELECT name, url, author, title, date, date_accessed, download_copy, download_path 
                FROM bookmarks")?;

            let bookmark_iter = stmt.query_map([], |row| {
                Ok(Bookmark {
                    name: row.get(0)?,
                    url: row.get(1)?,
                    author: row.get(2)?,
                    title: row.get(3)?,
                    date: row.get(4)?,
                    date_accessed: row.get(5)?,
                    download_copy: row.get(6)?,
                    download_path: (row.get::<usize, Option<String>>(7)?)
                        .map(|s| Path::new(&s).to_path_buf()),
                    // download_path: match row.get::<usize, Option<String>>(7)? {
                    //     None => None,
                    //     Some(path_str) => Some(Path::new(&path_str).to_path_buf()),
                    // },
                })
            })?;

            for bk in bookmark_iter.flatten() {
                bookmarks.push(bk);
            }
        }

        Ok(bookmarks)
    }
}

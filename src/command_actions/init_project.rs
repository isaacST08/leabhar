use color_eyre::{Result, eyre::WrapErr, eyre::eyre};
use std::fs;
use std::path::Path;

use crate::bookmark_db::BookmarkDB;

pub fn init_project() -> Result<()> {
    let proj_path = Path::new("./.leabhar");

    if proj_path.is_dir() {
        Err(eyre!("Leabhar project already exists."))?;
    } else {
        fs::create_dir(proj_path).wrap_err("Failed to create leabhar project directory")?;

        // -- Database --
        let mut bookmark_db = BookmarkDB::new(&proj_path.to_path_buf())?;
        bookmark_db.close();

        // -- Downloads --
        let downloads_dir = proj_path.join("downloads");

        // Create downloads directory.
        if !downloads_dir.is_dir() {
            fs::create_dir(downloads_dir).wrap_err("Failed to create downloads directory")?;
        }
    }

    Ok(())
}

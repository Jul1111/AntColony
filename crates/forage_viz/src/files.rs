//! Writing the files of the user.

use std::ffi::OsString;
use std::fs::File;
use std::io::Write;
use std::path::Path;

/// Writes `text` to `path`, whose folder is created if needed.
///
/// The file is written beside `path`, then takes its place: when the application is
/// stopped or the disk is full, the former file is still whole.
pub fn write(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    // A link stays a link: the file it leads to is replaced.
    let target = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let mut name = OsString::from(target.file_name().unwrap_or_default());
    name.push(".part");
    let part = target.with_file_name(name);
    let written = File::create(&part)
        .and_then(|mut file| {
            file.write_all(text.as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| std::fs::rename(&part, &target));
    if written.is_err() {
        // Best effort: the error that matters is the first one.
        let _ = std::fs::remove_file(&part);
    }
    written
}

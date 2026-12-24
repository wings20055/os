use std::{fs, io, path::Path};

pub fn rm(recursive: bool, force: bool, path: &Path) -> io::Result<()> {
    // `/`, `.` and `..` have no file name.
    if path.file_name().is_none() {
        return Err(io::Error::other("refusing to remove this directory"));
    }
    // symlink_metadata, so a link is removed rather than what it points to.
    let meta = match fs::symlink_metadata(path) {
        Err(e) if force && e.kind() == io::ErrorKind::NotFound => return Ok(()),
        other => other?,
    };
    if !meta.is_dir() {
        fs::remove_file(path)
    } else if recursive {
        fs::remove_dir_all(path)
    } else {
        Err(io::Error::other("is a directory (use -r)"))
    }
}

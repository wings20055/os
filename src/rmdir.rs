use std::{fs, io, path::Path};

/// Removes a directory, which must be empty.
pub fn rmdir(path: &Path) -> io::Result<()> {
    fs::remove_dir(path)
}

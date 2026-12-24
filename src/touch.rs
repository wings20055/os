use std::{
    fs::{File, FileTimes},
    io,
    path::Path,
    time::SystemTime,
};

/// Creates the file if it's missing, otherwise updates its timestamps.
pub fn touch(path: &Path) -> io::Result<()> {
    if !path.exists() {
        File::create(path)?;
        return Ok(());
    }
    let now = SystemTime::now();
    File::open(path)?.set_times(FileTimes::new().set_accessed(now).set_modified(now))
}

use std::{env, io, path::PathBuf};

/// Changes the current directory, defaulting to the home directory.
pub fn cd(path: Option<PathBuf>) -> io::Result<()> {
    let path = path
        .or_else(env::home_dir)
        .ok_or_else(|| io::Error::other("no home directory"))?;
    env::set_current_dir(path)
}

use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
};

pub fn ls(all: bool, path: PathBuf) -> io::Result<()> {
    let mut out = io::stdout().lock();
    if !path.is_dir() {
        // Errors here if the path doesn't exist.
        fs::symlink_metadata(&path)?;
        return writeln!(out, "{}", path.display());
    }

    let mut names = Vec::new();
    if all {
        names.push(".".to_string());
        names.push("..".to_string());
    }
    for entry in fs::read_dir(&path)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if all || !name.starts_with('.') {
            names.push(name);
        }
    }
    names.sort();
    for name in names {
        writeln!(out, "{name}")?;
    }
    Ok(())
}

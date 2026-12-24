use std::{
    fs, io,
    os::unix::fs::{MetadataExt, symlink},
    path::{Path, PathBuf},
};

pub fn cp(recursive: bool, src: &Path, dest: &Path) -> io::Result<()> {
    let target = target_path(src, dest);
    if fs::metadata(src)?.is_dir() {
        if !recursive {
            return Err(io::Error::other("is a directory (use -r)"));
        }
        if resolve(&target)?.starts_with(fs::canonicalize(src)?) {
            return Err(io::Error::other("cannot copy a directory into itself"));
        }
        copy_dir(src, &target)
    } else {
        copy_file(src, &target)
    }
}

/// Where `src` ends up: inside `dest` if that's a directory, otherwise `dest`.
pub(crate) fn target_path(src: &Path, dest: &Path) -> PathBuf {
    match src.file_name() {
        Some(name) if dest.is_dir() => dest.join(name),
        _ => dest.to_path_buf(),
    }
}

/// Copies a directory's contents, recreating symlinks instead of following them.
pub(crate) fn copy_dir(src: &Path, target: &Path) -> io::Result<()> {
    if !target.is_dir() {
        fs::create_dir(target)?;
    }
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let (from, to) = (entry.path(), target.join(entry.file_name()));
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_dir(&from, &to)?;
        } else if kind.is_symlink() {
            symlink(fs::read_link(&from)?, &to)?;
        } else {
            copy_file(&from, &to)?;
        }
    }
    Ok(())
}

pub(crate) fn copy_file(src: &Path, target: &Path) -> io::Result<()> {
    // fs::copy truncates the target first, so copying a file onto itself
    // (including through a link) would wipe it.
    if let Ok(t) = fs::metadata(target) {
        let s = fs::metadata(src)?;
        if (s.dev(), s.ino()) == (t.dev(), t.ino()) {
            return Err(io::Error::other("source and destination are the same file"));
        }
    }
    fs::copy(src, target)?;
    Ok(())
}

/// Like canonicalize, but the last component is allowed not to exist.
fn resolve(path: &Path) -> io::Result<PathBuf> {
    if path.exists() {
        return fs::canonicalize(path);
    }
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    Ok(fs::canonicalize(parent)?.join(path.file_name().unwrap_or_default()))
}

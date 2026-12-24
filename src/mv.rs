use crate::cp::{copy_dir, copy_file, target_path};
use std::{fs, io, os::unix::fs::symlink, path::Path};

pub fn mv(src: &Path, dest: &Path) -> io::Result<()> {
    let target = target_path(src, dest);
    match fs::rename(src, &target) {
        Err(e) if e.kind() == io::ErrorKind::CrossesDevices => move_across(src, &target),
        other => other,
    }
}

/// rename can't cross filesystems, so copy and then delete the original.
fn move_across(src: &Path, target: &Path) -> io::Result<()> {
    let kind = fs::symlink_metadata(src)?.file_type();
    if let Ok(existing) = fs::symlink_metadata(target) {
        if kind.is_dir() || existing.is_dir() {
            return Err(io::Error::other("destination already exists"));
        }
        // Replace the target itself, as rename would, not what it links to.
        fs::remove_file(target)?;
    }
    if kind.is_dir() {
        copy_dir(src, target)?;
        fs::remove_dir_all(src)
    } else {
        if kind.is_symlink() {
            symlink(fs::read_link(src)?, target)?;
        } else {
            copy_file(src, target)?;
        }
        fs::remove_file(src)
    }
}

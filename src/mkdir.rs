use std::{fs, io, path::Path};

pub fn mkdir(parents: bool, path: &Path) -> io::Result<()> {
    if parents {
        fs::create_dir_all(path)
    } else {
        fs::create_dir(path)
    }
}

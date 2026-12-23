use std::{fs::File, io::prelude::*, io::*, path::Path, *};

pub fn wcat(path: &Path) -> io::Result<()> {
    let mut f = File::open(path)?;
    io::copy(&mut f, &mut io::stdout())?;
    Ok(())
}

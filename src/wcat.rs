use std::{fs::File, io::prelude::*, io::*, path::Path, *};

pub fn wcat(path: &Path) -> io::Result<()> {
    let mut f = File::open(path)?;
    let mut buffer = [0, 255];
    let buf = f.read(&mut buffer)?;
    println!("{}", buf);
    Ok(())
}

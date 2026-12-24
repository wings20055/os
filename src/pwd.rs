use std::{env, io};

pub fn pwd() -> io::Result<()> {
    println!("{}", env::current_dir()?.display());
    Ok(())
}

use std::{
    fs::File,
    io::{self, BufRead, BufReader, Write},
    path::Path,
};

pub fn head(lines: usize, path: &Path) -> io::Result<()> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut out = io::stdout().lock();
    let mut line = Vec::new();
    for _ in 0..lines {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        out.write_all(&line)?;
    }
    Ok(())
}

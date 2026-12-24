use std::{
    collections::VecDeque,
    fs::File,
    io::{self, BufRead, BufReader, Write},
    path::Path,
};

pub fn tail(lines: usize, path: &Path) -> io::Result<()> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut last: VecDeque<Vec<u8>> = VecDeque::new();
    loop {
        let mut line = Vec::new();
        if reader.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        last.push_back(line);
        if last.len() > lines {
            last.pop_front();
        }
    }
    let mut out = io::stdout().lock();
    for line in last {
        out.write_all(&line)?;
    }
    Ok(())
}

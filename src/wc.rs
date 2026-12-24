use std::{fs, io, path::Path};

/// Prints line, word and byte counts.
pub fn wc(path: &Path) -> io::Result<()> {
    let data = fs::read(path)?;
    let lines = data.iter().filter(|b| **b == b'\n').count();
    let words = data
        .split(|b| b.is_ascii_whitespace())
        .filter(|w| !w.is_empty())
        .count();
    println!("{lines} {words} {} {}", data.len(), path.display());
    Ok(())
}

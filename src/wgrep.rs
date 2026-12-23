use regex::Regex;
use std::{
    fs::File,
    io::prelude::*,
    io::{self, BufRead, BufReader},
    path::{Path, PathBuf},
    *,
};

pub fn wgrep(ignore: String, pattern: Regex, paths: Vec<PathBuf>) -> io::Result<()> {
    let mut output: Vec<(String, usize, String)> = Vec::new();
    for f in paths {
        let file = File::open(&f.as_path())?;
        let reader = BufReader::new(file);
        for (i, line) in reader.lines().enumerate() {
            let line = line?;
            if pattern.is_match(&line) {
                output.push((f.display().to_string(), i, line));
            } else {
                return Ok(());
            };
        }
    }
    for out in output {
        println!("{:?}", out);
    }
    Ok(())
}

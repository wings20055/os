use ::os::wcat::{self, wcat};
use std::{
    error::Error,
    io::{self, Read, Write},
    iter::FromIterator,
    iter::*,
    path::Path,
    string::*,
};

#[derive(Debug, Default)]
pub struct Options {
    verbose: bool,
    // output: Option<String>,
    args: Vec<String>,
}

impl Options {
    pub fn parse(&self, cmd: &str) -> Result<Options, String> {
        let mut opts = Options::default();
        let mut tokens = cmd.split_whitespace();
        while let Some(tok) = tokens.next() {
            match tok {
                "-v" | "--verbose" => opts.verbose = true,
                //TODO deal with other functions or whatever shit
                //
                "wcat" => {
                    let path: &Path = Path::new(tokens.next().unwrap().trim());
                    wcat(path);
                }
                t if t.starts_with('-') => return Err(format!("Unknown option {}", t)),
                t => opts.args.push(t.to_string()),
            }
        }
        Ok(opts)
    }
}

fn main() -> io::Result<()> {
    let mut cmd = String::new();
    io::stdin().read_line(&mut cmd)?;
    let opt = Options::default();
    opt.parse(&cmd);

    Ok(())
}

use ::os::wcat::*;
use clap::Parser;
use os::wgrep::wgrep;
use regex::Regex;
use std::{
    error::Error,
    io::{self, Read, Write},
    iter::{FromIterator, *},
    path::{Path, PathBuf},
    process,
    string::*,
};

#[derive(Clone, Debug, Parser)]
#[command(no_binary_name = true)]
pub enum Commands {
    Wcat {
        path: PathBuf,
    },
    Wgrep {
        #[arg(short, long)]
        ignore_case: String,
        pattern: Regex,
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
    Exit,
}

impl Commands {
    pub fn run(line: &str) {
        match Commands::try_parse_from(line.split_whitespace()) {
            Ok(Commands::Wcat { path }) => {
                if let Err(e) = wcat(&path) {
                    eprintln!("wcat {} {e}", path.display());
                }
            }
            Ok(Commands::Wgrep {
                ignore_case,
                pattern,
                files,
            }) => {
                if let Err(e) = wgrep(ignore_case.clone(), pattern.clone(), files.clone()) {
                    eprintln!("wgrep {:?} {e}", (ignore_case, pattern, files));
                }
            }
            Ok(Commands::Exit) => {
                std::process::exit(0);
            }
            Err(e) => todo!(),
        }
    }
}

fn main() -> io::Result<()> {
    let mut cmd = String::new();
    loop {
        print!("> ");
        io::stdout().flush();
        cmd.clear();
        if io::stdin().read_line(&mut cmd)? == 0 {
            return Ok(());
        }
        if !cmd.trim().is_empty() {
            Commands::run(&cmd);
        }
    }
    Ok(())
}

use clap::Parser;
use os::{
    cat::wcat, cd::cd, cp::cp, echo::echo, grep::wgrep, head::head, ls::ls, mkdir::mkdir, mv::mv,
    pwd::pwd, rm::rm, rmdir::rmdir, tail::tail, touch::touch, wc::wc,
};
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
    Ls {
        #[arg(short, long)]
        all: bool,
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    Cd {
        path: Option<PathBuf>,
    },
    Pwd,
    #[command(disable_help_flag = true)]
    Echo {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        words: Vec<String>,
    },
    Mkdir {
        #[arg(short, long)]
        parents: bool,
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },
    Rmdir {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },
    Touch {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },
    Rm {
        #[arg(short, long)]
        recursive: bool,
        #[arg(short, long)]
        force: bool,
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },
    Cp {
        #[arg(short, long)]
        recursive: bool,
        src: PathBuf,
        dest: PathBuf,
    },
    Mv {
        src: PathBuf,
        dest: PathBuf,
    },
    Head {
        #[arg(short = 'n', long, default_value_t = 10)]
        lines: usize,
        path: PathBuf,
    },
    Tail {
        #[arg(short = 'n', long, default_value_t = 10)]
        lines: usize,
        path: PathBuf,
    },
    Wc {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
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
            Ok(Commands::Ls { all, path }) => {
                if let Err(e) = ls(all, path.clone()) {
                    eprintln!("ls {} {e}", path.display());
                }
            }
            Ok(Commands::Cd { path }) => {
                if let Err(e) = cd(path.clone()) {
                    eprintln!("cd {} {e}", path.unwrap_or_default().display());
                }
            }
            Ok(Commands::Pwd) => {
                if let Err(e) = pwd() {
                    eprintln!("pwd {e}");
                }
            }
            Ok(Commands::Echo { words }) => echo(&words),
            Ok(Commands::Mkdir { parents, paths }) => {
                for path in paths {
                    if let Err(e) = mkdir(parents, &path) {
                        eprintln!("mkdir {} {e}", path.display());
                    }
                }
            }
            Ok(Commands::Rmdir { paths }) => {
                for path in paths {
                    if let Err(e) = rmdir(&path) {
                        eprintln!("rmdir {} {e}", path.display());
                    }
                }
            }
            Ok(Commands::Touch { paths }) => {
                for path in paths {
                    if let Err(e) = touch(&path) {
                        eprintln!("touch {} {e}", path.display());
                    }
                }
            }
            Ok(Commands::Rm {
                recursive,
                force,
                paths,
            }) => {
                for path in paths {
                    if let Err(e) = rm(recursive, force, &path) {
                        eprintln!("rm {} {e}", path.display());
                    }
                }
            }
            Ok(Commands::Cp {
                recursive,
                src,
                dest,
            }) => {
                if let Err(e) = cp(recursive, &src, &dest) {
                    eprintln!("cp {} {e}", src.display());
                }
            }
            Ok(Commands::Mv { src, dest }) => {
                if let Err(e) = mv(&src, &dest) {
                    eprintln!("mv {} {e}", src.display());
                }
            }
            Ok(Commands::Head { lines, path }) => {
                if let Err(e) = head(lines, &path) {
                    eprintln!("head {} {e}", path.display());
                }
            }
            Ok(Commands::Tail { lines, path }) => {
                if let Err(e) = tail(lines, &path) {
                    eprintln!("tail {} {e}", path.display());
                }
            }
            Ok(Commands::Wc { paths }) => {
                for path in paths {
                    if let Err(e) = wc(&path) {
                        eprintln!("wc {} {e}", path.display());
                    }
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

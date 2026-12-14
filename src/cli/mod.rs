//! Command-line parsing and the headless `scan` command.
//!
//! The GUI is the default when no arguments are given; `scan` runs without
//! opening a window, which makes Tessera usable on servers over SSH.

use std::path::PathBuf;

use tessera::scanner::ScanOptions;

#[derive(Debug, Clone, PartialEq)]
pub struct ScanRequest {
    pub opts: ScanOptions,
    pub json: Option<PathBuf>,
    pub csv: Option<PathBuf>,
    pub html: Option<PathBuf>,
    pub snapshot: Option<PathBuf>,
    pub top: usize,
    pub export_depth: Option<u16>,
    pub min_size: u64,
    pub csv_limit: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Gui {
        path: Option<PathBuf>,
        shot: Option<PathBuf>,
        views: usize,
    },
    Scan(ScanRequest),
    Help,
    Version,
}

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command, String> {
    let args: Vec<String> = args.into_iter().collect();
    let Some(first) = args.first() else {
        return Ok(Command::Gui {
            path: None,
            shot: None,
            views: 1,
        });
    };

    match first.as_str() {
        "--help" | "-h" | "help" => Ok(Command::Help),
        "--version" | "-V" | "version" => Ok(Command::Version),
        "scan" => parse_scan(&args[1..]),
        "--shot" | "--views" => parse_gui(&args),
        other if other.starts_with('-') => Err(format!("unknown option '{other}'")),
        other => {
            if args.len() > 1 {
                return Err("only one path can be opened in the GUI".to_string());
            }
            Ok(Command::Gui {
                path: Some(PathBuf::from(other)),
                shot: None,
                views: 1,
            })
        }
    }
}

fn parse_gui(args: &[String]) -> Result<Command, String> {
    let mut shot = None;
    let mut path = None;
    let mut views = 1usize;
    let mut index = 0usize;
    while index < args.len() {
        match args[index].as_str() {
            "--shot" => {
                shot = Some(PathBuf::from(value(args, &mut index, "--shot")?));
            }
            "--views" => {
                let raw = value(args, &mut index, "--views")?;
                let count: usize = raw
                    .parse()
                    .map_err(|_| format!("--views needs a number, not '{raw}'"))?;
                views = count.clamp(1, 4);
            }
            "--help" | "-h" => return Ok(Command::Help),
            other if other.starts_with('-') => {
                return Err(format!("unknown option '{other}'"));
            }
            other => {
                if path.is_some() {
                    return Err("only one path can be opened in the GUI".to_string());
                }
                path = Some(PathBuf::from(other));
            }
        }
        index += 1;
    }
    Ok(Command::Gui { path, shot, views })
}

fn parse_scan(args: &[String]) -> Result<Command, String> {
    if args.is_empty() {
        return Err("`scan` needs a path".to_string());
    }

    let mut request = ScanRequest {
        opts: ScanOptions::new(""),
        json: None,
        csv: None,
        html: None,
        snapshot: None,
        top: 20,
        export_depth: None,
        min_size: 0,
        csv_limit: None,
    };
    let mut path: Option<PathBuf> = None;
    let mut index = 0usize;

    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--json" => {
                request.json = Some(PathBuf::from(value(args, &mut index, arg)?));
            }
            "--csv" => {
                request.csv = Some(PathBuf::from(value(args, &mut index, arg)?));
            }
            "--html" => {
                request.html = Some(PathBuf::from(value(args, &mut index, arg)?));
            }
            "--snapshot" => {
                request.snapshot = Some(PathBuf::from(value(args, &mut index, arg)?));
            }
            "--top" => {
                request.top = number::<usize>(value(args, &mut index, arg)?, arg)?;
            }
            "--min-size" => {
                request.min_size = tessera::format::parse_size(&value(args, &mut index, arg)?)
                    .ok_or_else(|| "invalid size for --min-size (try 10mb)".to_string())?;
            }
            "--depth" => {
                request.export_depth = Some(number::<u16>(value(args, &mut index, arg)?, arg)?);
            }
            "--csv-limit" => {
                request.csv_limit = Some(number::<usize>(value(args, &mut index, arg)?, arg)?);
            }
            "--threads" => {
                request.opts.threads = Some(number::<usize>(value(args, &mut index, arg)?, arg)?);
            }
            "--one-file-system" => request.opts.one_file_system = true,
            "--skip-hidden" => request.opts.skip_hidden = true,
            "--streams" => request.opts.streams = true,
            "--help" | "-h" => return Ok(Command::Help),
            other if other.starts_with('-') => {
                return Err(format!("unknown option '{other}'"));
            }
            other => {
                if path.is_some() {
                    return Err(format!("unexpected extra path '{other}'"));
                }
                path = Some(PathBuf::from(other));
            }
        }
        index += 1;
    }

    let path = path.ok_or_else(|| "`scan` needs a path".to_string())?;
    request.opts.root = path;
    Ok(Command::Scan(request))
}

fn value(args: &[String], index: &mut usize, option: &str) -> Result<String, String> {
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("{option} needs a value"))
}

fn number<T: std::str::FromStr>(text: String, option: &str) -> Result<T, String> {
    text.parse::<T>()
        .map_err(|_| format!("invalid number for {option}: {text}"))
}

mod help;
mod interrupt;
mod run;
pub use help::HELP;
pub use run::run;

#[cfg(test)]
mod tests;

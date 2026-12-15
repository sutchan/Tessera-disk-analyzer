//! Command-line parsing and the headless `scan` command.
//!
//! The GUI is the default when no arguments are given; `scan` runs without
//! opening a window, which makes Tessera usable on servers over SSH.

use std::ffi::{OsStr, OsString};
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

pub fn parse<I, S>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let args: Vec<OsString> = args.into_iter().map(Into::into).collect();
    let Some(first) = args.first() else {
        return Ok(Command::Gui {
            path: None,
            shot: None,
            views: 1,
        });
    };

    let shown = first.to_string_lossy();
    match shown.as_ref() {
        "--help" | "-h" | "help" => Ok(Command::Help),
        "--version" | "-V" | "version" => Ok(Command::Version),
        "scan" => parse_scan(&args[1..]),
        "--shot" | "--views" => parse_gui(&args),
        other if other.starts_with('-') => Err(format!("unknown option '{other}'")),
        _ => {
            if args.len() > 1 {
                return Err("only one path can be opened in the GUI".to_string());
            }
            Ok(Command::Gui {
                path: Some(PathBuf::from(first.clone())),
                shot: None,
                views: 1,
            })
        }
    }
}

fn parse_gui(args: &[OsString]) -> Result<Command, String> {
    let mut shot = None;
    let mut path = None;
    let mut views = 1usize;
    let mut index = 0usize;
    while index < args.len() {
        let shown = args[index].to_string_lossy();
        match shown.as_ref() {
            "--shot" => {
                shot = Some(PathBuf::from(value(args, &mut index, "--shot")?));
            }
            "--views" => {
                let raw = value(args, &mut index, "--views")?;
                let count: usize = number(&raw, "--views")?;
                views = count.clamp(1, 4);
            }
            "--help" | "-h" => return Ok(Command::Help),
            other if other.starts_with('-') => {
                return Err(format!("unknown option '{other}'"));
            }
            _ => {
                if path.is_some() {
                    return Err("only one path can be opened in the GUI".to_string());
                }
                path = Some(PathBuf::from(args[index].clone()));
            }
        }
        index += 1;
    }
    Ok(Command::Gui { path, shot, views })
}

fn parse_scan(args: &[OsString]) -> Result<Command, String> {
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
        let shown = args[index].to_string_lossy();
        let arg = shown.as_ref();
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
                request.top = number::<usize>(&value(args, &mut index, arg)?, arg)?;
            }
            "--min-size" => {
                let raw = value(args, &mut index, arg)?;
                let text = raw.to_string_lossy();
                request.min_size = tessera::format::parse_size(&text)
                    .ok_or_else(|| "invalid size for --min-size (try 10mb)".to_string())?;
            }
            "--depth" => {
                request.export_depth = Some(number::<u16>(&value(args, &mut index, arg)?, arg)?);
            }
            "--csv-limit" => {
                request.csv_limit = Some(number::<usize>(&value(args, &mut index, arg)?, arg)?);
            }
            "--threads" => {
                request.opts.threads = Some(number::<usize>(&value(args, &mut index, arg)?, arg)?);
            }
            "--one-file-system" => request.opts.one_file_system = true,
            "--skip-hidden" => request.opts.skip_hidden = true,
            "--streams" => request.opts.streams = true,
            "--help" | "-h" => return Ok(Command::Help),
            other if other.starts_with('-') => {
                return Err(format!("unknown option '{other}'"));
            }
            _ => {
                if path.is_some() {
                    return Err(format!("unexpected extra path '{arg}'"));
                }
                path = Some(PathBuf::from(args[index].clone()));
            }
        }
        index += 1;
    }

    let path = path.ok_or_else(|| "`scan` needs a path".to_string())?;
    request.opts.root = path;
    Ok(Command::Scan(request))
}

fn value(args: &[OsString], index: &mut usize, option: &str) -> Result<OsString, String> {
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("{option} needs a value"))
}

fn number<T: std::str::FromStr>(text: &OsStr, option: &str) -> Result<T, String> {
    let shown = text.to_string_lossy();
    shown
        .parse::<T>()
        .map_err(|_| format!("invalid number for {option}: {shown}"))
}

mod help;
mod interrupt;
mod run;
pub use help::HELP;
pub use run::run;

#[cfg(test)]
mod tests;

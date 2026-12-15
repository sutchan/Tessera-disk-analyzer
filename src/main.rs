#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod cli;

#[cfg(feature = "gui")]
mod app;
#[cfg(feature = "gui")]
mod fonts;
#[cfg(feature = "gui")]
mod ui;

use std::process::ExitCode;

fn main() -> ExitCode {
    let command = match cli::parse(std::env::args_os().skip(1)) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("error: {message}\n");
            eprint!("{}", cli::HELP);
            return ExitCode::from(2);
        }
    };

    match command {
        cli::Command::Help => {
            print!("{}", cli::HELP);
            ExitCode::SUCCESS
        }
        cli::Command::Version => {
            println!("{} {}", tessera::APP_NAME, env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        cli::Command::Scan(request) => {
            let code = cli::run(request);
            if code == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(code as u8)
            }
        }
        cli::Command::Gui { path, shot, views } => run_gui(path, shot, views),
    }
}

#[cfg(feature = "gui")]
fn run_gui(
    path: Option<std::path::PathBuf>,
    shot: Option<std::path::PathBuf>,
    views: usize,
) -> ExitCode {
    match app::run(path, shot, views) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: could not start the GUI: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(feature = "gui"))]
fn run_gui(
    _path: Option<std::path::PathBuf>,
    _shot: Option<std::path::PathBuf>,
    _views: usize,
) -> ExitCode {
    eprintln!(
        "This build has no GUI. Use `tessera-cli scan <PATH>` or rebuild with `--features gui`."
    );
    ExitCode::FAILURE
}

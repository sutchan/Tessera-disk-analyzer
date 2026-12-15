//! Console companion for the GUI executable.
//!
//! `tessera` is built with the Windows GUI subsystem so double-clicking it
//! never flashes a terminal. Servers and scripts use this console binary for
//! the same headless `scan` command.

#[path = "../cli/mod.rs"]
mod cli;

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
        cli::Command::Gui { .. } => {
            eprintln!("This is the console-only binary. Use `tessera` for the GUI.");
            ExitCode::from(2)
        }
    }
}

use std::io::Write;

use tessera::format::human_size;
use tessera::scanner::Scanner;

use super::ScanRequest;

mod progress;
use progress::draw_progress;

/// Writes to stdout without panicking when the consumer closes the pipe early
/// (`tessera-cli ... | head`). Broken pipes are deliberately ignored.
fn out(args: std::fmt::Arguments<'_>) {
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_fmt(args);
    let _ = stdout.flush();
}

/// Same contract as [`out`], for diagnostics on stderr.
pub(super) fn err(args: std::fmt::Arguments<'_>) {
    let mut stderr = std::io::stderr().lock();
    let _ = stderr.write_fmt(args);
    let _ = stderr.flush();
}

/// Runs a headless scan with a single-line progress display on stderr.
pub fn run(request: ScanRequest) -> i32 {
    let root = request.opts.root.clone();
    if !root.exists() {
        err(format_args!(
            "error: path does not exist: {}\n",
            root.display()
        ));
        return 1;
    }
    out(format_args!(
        "{} {} — scanning {}\n",
        tessera::APP_NAME,
        env!("CARGO_PKG_VERSION"),
        root.display()
    ));

    let scanner = match Scanner::start(request.opts.clone()) {
        Ok(scanner) => scanner,
        Err(error) => {
            err(format_args!(
                "error: cannot scan {}: {error}\n",
                root.display()
            ));
            return 1;
        }
    };

    // Signal handlers only flip a flag; the loop turns it into a cancelled
    // tree so the existing report/snapshot export path still runs.
    let interrupted = super::interrupt::install();
    let mut last_draw = std::time::Instant::now();
    loop {
        if super::interrupt::requested(&interrupted) {
            scanner.cancel();
            err(format_args!("\ninterrupt received, stopping scan…\n"));
            break;
        }
        let progress = scanner.snapshot();
        if progress.finished {
            draw_progress(&progress);
            err(format_args!("\n"));
            break;
        }
        if last_draw.elapsed() >= std::time::Duration::from_millis(150) {
            draw_progress(&progress);
            last_draw = std::time::Instant::now();
        }
        std::thread::sleep(std::time::Duration::from_millis(60));
    }

    let Some(result) = scanner.join() else {
        err(format_args!("error: scanner stopped without a result\n"));
        return 1;
    };

    out(format_args!(
        "\n{}",
        tessera::export::text_report(&result.tree, request.top)
    ));
    if result.tree.cancelled {
        out(format_args!(
            "\nScan was cancelled; figures are incomplete.\n"
        ));
    }
    if !result.errors.is_empty() {
        out(format_args!("\nSkipped due to access errors:\n"));
        for error in result.errors.iter().take(5) {
            out(format_args!("  {error}\n"));
        }
    }

    let export_opts = tessera::export::ExportOptions {
        max_depth: request.export_depth,
        min_size: request.min_size,
    };

    if let Some(path) = &request.json {
        match tessera::export::write_json(&result.tree, path, export_opts) {
            Ok(bytes) => out(format_args!(
                "\nJSON report  {} ({})\n",
                path.display(),
                human_size(bytes)
            )),
            Err(error) => {
                err(format_args!(
                    "error: could not write {}: {error}\n",
                    path.display()
                ));
                return 1;
            }
        }
    }
    if let Some(path) = &request.csv {
        match tessera::export::write_csv(&result.tree, path, request.csv_limit, request.min_size) {
            Ok(rows) => out(format_args!(
                "CSV report   {} ({rows} rows)\n",
                path.display()
            )),
            Err(error) => {
                err(format_args!(
                    "error: could not write {}: {error}\n",
                    path.display()
                ));
                return 1;
            }
        }
    }
    if let Some(path) = &request.html {
        match tessera::export::write_html(&result.tree, path, export_opts, None) {
            Ok(bytes) => out(format_args!(
                "HTML report  {} ({})\n",
                path.display(),
                human_size(bytes)
            )),
            Err(error) => {
                err(format_args!(
                    "error: could not write {}: {error}\n",
                    path.display()
                ));
                return 1;
            }
        }
    }
    if let Some(path) = &request.snapshot {
        match tessera::cache::save(&result.tree, path) {
            Ok(bytes) => out(format_args!(
                "Snapshot     {} ({})\n",
                path.display(),
                human_size(bytes)
            )),
            Err(error) => {
                err(format_args!(
                    "error: could not write {}: {error}\n",
                    path.display()
                ));
                return 1;
            }
        }
    }
    exit_code(result.tree.cancelled)
}

/// Exit status for a finished CLI scan.
///
/// `0` means the report is complete. An interrupted scan still writes its
/// partial reports, but exits `130` (128 + SIGINT) so scripts cannot mistake
/// incomplete figures for a complete run.
pub(super) fn exit_code(cancelled: bool) -> i32 {
    if cancelled {
        130
    } else {
        0
    }
}

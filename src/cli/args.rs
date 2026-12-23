//! Shared token helpers for the GUI and `scan` argument parsers.

use std::ffi::{OsStr, OsString};

/// Known option flags, used to stop `--json --csv out.csv` from consuming
/// `--csv` as a filename and leaving a stray `--csv` file in the working dir.
fn is_option(text: &str) -> bool {
    matches!(
        text,
        "--help"
            | "-h"
            | "--version"
            | "-V"
            | "--shot"
            | "--views"
            | "--json"
            | "--csv"
            | "--html"
            | "--snapshot"
            | "--top"
            | "--min-size"
            | "--depth"
            | "--csv-limit"
            | "--threads"
            | "--one-file-system"
            | "--skip-hidden"
            | "--streams"
    )
}

pub(super) fn value(
    args: &[OsString],
    index: &mut usize,
    option: &str,
) -> Result<OsString, String> {
    *index += 1;
    let next = args
        .get(*index)
        .cloned()
        .ok_or_else(|| format!("{option} needs a value"))?;
    if is_option(&next.to_string_lossy()) {
        return Err(format!("{option} needs a value"));
    }
    Ok(next)
}

pub(super) fn number<T: std::str::FromStr>(text: &OsStr, option: &str) -> Result<T, String> {
    let shown = text.to_string_lossy();
    shown
        .parse::<T>()
        .map_err(|_| format!("invalid number for {option}: {shown}"))
}

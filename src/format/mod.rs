//! Small formatting helpers shared by the GUI and the CLI.

use std::time::{SystemTime, UNIX_EPOCH};

const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

/// `1.4 GB`, `812 KB`, `17 B`.
pub fn human_size(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} B", bytes)
    } else if value >= 100.0 {
        format!("{:.0} {}", value, UNITS[unit])
    } else {
        format!("{:.1} {}", value, UNITS[unit])
    }
}

/// Very compact form for tight treemap tiles: `1.4G`, `812K`.
pub fn compact_size(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{}B", bytes)
    } else if value >= 10.0 {
        format!("{:.0}{}", value, &UNITS[unit][..1])
    } else {
        format!("{:.1}{}", value, &UNITS[unit][..1])
    }
}

/// `1,234,567`.
pub fn human_count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// `37.2%` of a total. Returns `0.0%` for empty totals.
pub fn percent(part: u64, total: u64) -> String {
    if total == 0 {
        return "0.0%".to_string();
    }
    let p = part as f64 / total as f64 * 100.0;
    if p >= 10.0 {
        format!("{:.0}%", p)
    } else {
        format!("{:.1}%", p)
    }
}

/// Parse sizes such as `1024`, `10kb`, `1.5 MB`, `2GiB`.
pub fn parse_size(text: &str) -> Option<u64> {
    let t = text.trim().to_ascii_lowercase().replace(' ', "");
    if t.is_empty() {
        return None;
    }
    let mut num = String::new();
    let mut rest = String::new();
    for ch in t.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            if rest.is_empty() {
                num.push(ch);
            } else {
                return None;
            }
        } else {
            rest.push(ch);
        }
    }
    if num.is_empty() || (rest.is_empty() && num.parse::<f64>().is_err()) {
        return None;
    }
    let value: f64 = num.parse().ok()?;
    let multiplier: f64 = match rest.as_str() {
        "" | "b" | "byte" | "bytes" => 1.0,
        "k" | "kb" | "kib" => 1024.0,
        "m" | "mb" | "mib" => 1024.0 * 1024.0,
        "g" | "gb" | "gib" => 1024.0 * 1024.0 * 1024.0,
        "t" | "tb" | "tib" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    let bytes = (value * multiplier).round();
    // Rust's float -> int cast saturates, which would silently turn an absurd
    // `--min-size 999999999999999999999tb` into `u64::MAX` (and an empty
    // report). Reject anything outside the representable range instead.
    // `u64::MAX as f64` rounds up to 2^64, hence the exclusive comparison.
    if !bytes.is_finite() || bytes < 0.0 || bytes >= u64::MAX as f64 {
        return None;
    }
    Some(bytes as u64)
}

/// `45s`, `2m 31s`, `1h 04m`.
pub fn human_duration(ms: u64) -> String {
    let secs = ms / 1000;
    if secs < 60 {
        format!("{:.1}s", ms as f64 / 1000.0)
    } else if secs < 3600 {
        format!("{}m {:02}s", secs / 60, secs % 60)
    } else {
        format!("{}h {:02}m", secs / 3600, (secs % 3600) / 60)
    }
}

pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// `2026-11-29 13:30 UTC` for report headers, without pulling in a date crate.
pub fn utc_timestamp(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let secs = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        secs / 3600,
        (secs % 3600) / 60
    )
}

mod time;
use time::civil_from_days;

#[cfg(test)]
mod tests;

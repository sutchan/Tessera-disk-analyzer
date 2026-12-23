//! Single-line progress rendering for the headless scan.

use tessera::format::{human_count, human_duration, human_size};
use tessera::scanner::Progress;

use super::err;

pub(super) fn draw_progress(progress: &Progress) {
    let mut line = format!(
        "  {:>9}  {:>10} files  {:>9} folders  {:>8}",
        human_size(progress.bytes),
        human_count(progress.files),
        human_count(progress.dirs),
        human_duration(progress.elapsed.as_millis() as u64)
    );
    if !progress.current_dir.is_empty() {
        let current = truncate(&progress.current_dir, 60);
        line.push_str("  ");
        line.push_str(&current);
    }
    if progress.errors > 0 {
        line.push_str(&format!("  [{} errors]", progress.errors));
    }
    err(format_args!("\r{line}\x1b[K"));
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

//! Shared interrupt flag for the headless scanner.
//!
//! The OS signal handler only flips a flag; the scan loop remains the single
//! place that calls `Scanner::cancel()` and finishes the export path.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub(crate) type Flag = Arc<AtomicBool>;

pub(crate) fn install() -> Flag {
    let flag = Arc::new(AtomicBool::new(false));
    match ctrlc::set_handler({
        let flag = Arc::clone(&flag);
        move || flag.store(true, Ordering::Relaxed)
    }) {
        Ok(()) => flag,
        Err(_) => flag, // A second `run()` in-process keeps polling without a hook.
    }
}

pub(crate) fn requested(flag: &Flag) -> bool {
    flag.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_starts_clear_and_can_be_set() {
        let flag = Arc::new(AtomicBool::new(false));
        assert!(!requested(&flag));
        flag.store(true, Ordering::Relaxed);
        assert!(requested(&flag));
    }
}

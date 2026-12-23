//! Unit tests for the reset-confirmation state machine.

use super::tabs::{next_reset_confirmation, ResetConfirmation};

#[test]
fn reset_needs_two_clicks() {
    let (armed, reset) = next_reset_confirmation(ResetConfirmation::Idle, true, false);
    assert_eq!(armed, ResetConfirmation::Pending);
    assert!(!reset, "第一次点击只能进入确认态");

    let (idle, reset) = next_reset_confirmation(armed, true, false);
    assert_eq!(idle, ResetConfirmation::Idle);
    assert!(reset, "第二次点击才执行恢复默认");
}

#[test]
fn cancel_or_idle_click_never_resets() {
    let (idle, reset) = next_reset_confirmation(ResetConfirmation::Pending, false, true);
    assert_eq!(idle, ResetConfirmation::Idle);
    assert!(!reset);

    let (idle, reset) = next_reset_confirmation(ResetConfirmation::Idle, false, false);
    assert_eq!(idle, ResetConfirmation::Idle);
    assert!(!reset);
}

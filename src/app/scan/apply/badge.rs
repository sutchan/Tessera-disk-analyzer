//! The one place that decides whether a finished scan earns a completion badge.

use std::time::Instant;

use crate::app::CompletionBadge;
use crate::ui::text::shorten;

/// 完成态徽标的唯一写入条件：真实扫描成功且未被取消。
///
/// 取消只产生部分结果（`tree.cancelled`），必须走 Info 消息而不是成功徽标，
/// 否则用户会把不完整的数字当成最终答案。
pub(super) fn completion_badge(
    elapsed_ms: u64,
    size: u64,
    files: u64,
    root: &str,
    cancelled: bool,
) -> Option<CompletionBadge> {
    if cancelled {
        return None;
    }
    Some(CompletionBadge {
        elapsed_ms,
        size,
        files,
        root: shorten(root, 60),
        at: Instant::now(),
    })
}

#[cfg(test)]
mod tests {
    use super::completion_badge;

    #[test]
    fn finished_scan_publishes_a_completion_badge() {
        let badge = completion_badge(12_300, 4096, 42, "C:/data", false).expect("完成态必须写入");
        assert_eq!(badge.elapsed_ms, 12_300);
        assert_eq!(badge.size, 4096);
        assert_eq!(badge.files, 42);
        assert_eq!(badge.root, "C:/data");
    }

    #[test]
    fn cancelled_scan_never_publishes_a_completion_badge() {
        // 取消只得到部分结果，绝不能挂上「扫描完成」徽标。
        assert!(completion_badge(1_000, 10, 1, "C:/data", true).is_none());
    }
}

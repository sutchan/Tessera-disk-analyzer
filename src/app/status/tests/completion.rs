//! Completion badge / status sweep interaction tests.

use std::time::{Duration, Instant};

use tessera::format::{human_count, human_size};
use tessera::i18n::Lang;

use crate::app::test_support::test_app;
use crate::app::{CompletionBadge, StatusKind, StatusMessage};

use crate::app::status::{completion_companion, STATUS_TTL};

fn badge() -> CompletionBadge {
    CompletionBadge {
        elapsed_ms: 12_300,
        size: 4096,
        files: 42,
        root: "C:/data".into(),
        at: Instant::now(),
    }
}

#[test]
fn error_survives_sweep_until_next_operation_clears_it() {
    let mut app = test_app();
    app.set_error("failed");
    app.sweep_status(Instant::now() + STATUS_TTL + Duration::from_secs(60));
    assert_eq!(
        app.status.as_ref().map(|m| m.kind),
        Some(StatusKind::Error),
        "Error 应在 sweep 后保留"
    );

    // 下一次扫描/操作主动清空；完成态徽标不受影响。
    app.set_completion(badge());
    app.clear_status_message();
    assert!(app.status.is_none());
    assert!(app.completion.is_some());

    // 后续 set_status 也自然覆盖旧 Error 的语义。
    app.set_error("failed again");
    app.set_status("scanning");
    assert_eq!(app.status.as_ref().map(|m| m.kind), Some(StatusKind::Info));
}

#[test]
fn completion_companion_avoids_duplicate_wording() {
    let badge = CompletionBadge {
        elapsed_ms: 12_300,
        size: 908 * 1024,
        files: 122,
        root: "E:/data".into(),
        at: Instant::now(),
    };
    let success = |text: &str| StatusMessage {
        kind: StatusKind::Success,
        text: text.into(),
        at: Instant::now(),
    };

    let en = completion_companion(
        Lang::En,
        &badge,
        &success("Scanned E:/data — 908 KB in 122 files (12.3 s)"),
    )
    .expect("英文扫描完成消息应改写");
    assert_eq!(
        en,
        format!(
            "E:/data — {} / {} files",
            human_size(badge.size),
            human_count(badge.files)
        )
    );
    assert!(!en.contains("Scan complete"));
    assert!(!en.contains("✓"));

    let zh = completion_companion(
        Lang::ZhCn,
        &badge,
        &success("扫描完成 E:/data — 908 KB，122 个文件（12.3 秒）"),
    )
    .expect("中文扫描完成消息应改写");
    assert_eq!(
        zh,
        format!(
            "E:/data — {} / {} 个文件",
            human_size(badge.size),
            human_count(badge.files)
        )
    );
    assert!(!zh.contains("扫描完成"));
    assert!(!zh.contains("用时"));

    // 其它成功消息与 Info/Error 不受影响。
    assert!(completion_companion(Lang::En, &badge, &success("Report exported")).is_none());
    let info = StatusMessage {
        kind: StatusKind::Info,
        text: "Scanned E:/data — 908 KB in 122 files (12.3 s)".into(),
        at: Instant::now(),
    };
    assert!(completion_companion(Lang::En, &badge, &info).is_none());
}

#[test]
fn completion_survives_the_status_sweep() {
    let mut app = test_app();
    app.set_success("Scanned");
    app.set_completion(badge());

    // 10 s 清理只丢瞬时消息，常驻完成态徽标必须留下。
    app.sweep_status(Instant::now() + STATUS_TTL + Duration::from_secs(60));
    assert!(app.status.is_none(), "瞬时消息应被清理");
    assert!(app.completion.is_some(), "完成态徽标不得被 8s/10s 清理");

    // 只有显式清空（新扫描 / 打开缓存 / 恢复快照 / 取消）才会移除徽标。
    app.clear_completion();
    assert!(app.completion.is_none());
}

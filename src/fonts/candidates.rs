//! Platform-specific system CJK font candidates, best effort.

#[cfg(target_os = "windows")]
pub(super) fn candidates() -> Vec<(&'static str, String, u32)> {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
    let font_dir = format!("{windir}\\Fonts");
    [
        "msyh.ttc",
        "msyhl.ttc",
        "Deng.ttf",
        "simhei.ttf",
        "simsun.ttc",
    ]
    .into_iter()
    .map(|file| ("windows-cjk", format!("{font_dir}\\{file}"), 0))
    .collect()
}

#[cfg(target_os = "macos")]
pub(super) fn candidates() -> Vec<(&'static str, String, u32)> {
    [
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/Library/Fonts/Arial Unicode.ttf",
        "/System/Library/Fonts/Supplemental/Songti.ttc",
    ]
    .into_iter()
    .map(|path| ("macos-cjk", path.to_string(), 0))
    .collect()
}

#[cfg(all(unix, not(target_os = "macos")))]
pub(super) fn candidates() -> Vec<(&'static str, String, u32)> {
    [
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        "/usr/share/fonts/truetype/arphic/uming.ttc",
        "/usr/share/fonts/opentype/noto/NotoSerifCJK-Regular.ttc",
    ]
    .into_iter()
    .map(|path| ("linux-cjk", path.to_string(), 0))
    .collect()
}

/// No system candidates are known on other targets; the brand face still
/// installs and Latin text keeps working (§9 cross-platform rule).
#[cfg(not(any(windows, unix)))]
pub(super) fn candidates() -> Vec<(&'static str, String, u32)> {
    Vec::new()
}

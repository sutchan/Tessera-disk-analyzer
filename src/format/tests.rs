use super::*;

#[test]
fn unix_timestamps_render_as_dates() {
    assert_eq!(utc_timestamp(1_795_958_749), "2026-11-29 13:25 UTC");
}

#[test]
fn sizes_are_human_readable() {
    assert_eq!(human_size(0), "0 B");
    assert_eq!(human_size(1024), "1.0 KB");
    assert_eq!(human_size(1536), "1.5 KB");
    assert_eq!(human_size(10 * 1024 * 1024), "10.0 MB");
    assert_eq!(human_size(900 * 1024), "900 KB");
}

#[test]
fn compact_sizes_fit_small_tiles() {
    assert_eq!(compact_size(1024), "1.0K");
    assert_eq!(compact_size(40 * 1024 * 1024), "40M");
    assert_eq!(compact_size(7), "7B");
}

#[test]
fn counts_use_thousands_separators() {
    assert_eq!(human_count(1), "1");
    assert_eq!(human_count(1234), "1,234");
    assert_eq!(human_count(1234567), "1,234,567");
}

#[test]
fn percents_are_readable() {
    assert_eq!(percent(0, 0), "0.0%");
    assert_eq!(percent(50, 100), "50%");
    assert_eq!(percent(1, 1000), "0.1%");
}

#[test]
fn size_parser_accepts_common_units() {
    assert_eq!(parse_size("100"), Some(100));
    assert_eq!(parse_size("1kb"), Some(1024));
    assert_eq!(parse_size("1.5 MB"), Some(1536 * 1024));
    assert_eq!(parse_size("2GiB"), Some(2 * 1024 * 1024 * 1024));
    assert_eq!(parse_size("nope"), None);
    assert_eq!(parse_size("12zz"), None);
}

#[test]
fn size_parser_rejects_values_beyond_u64() {
    assert_eq!(parse_size("999999999999999999999999999999tb"), None);
    assert_eq!(parse_size("1.5.2mb"), None);
    assert_eq!(parse_size("16eb"), None);
    assert_eq!(
        parse_size("18446744073709549568"),
        Some(18_446_744_073_709_549_568)
    );
}

#[test]
fn durations_are_human_readable() {
    assert_eq!(human_duration(500), "0.5s");
    assert_eq!(human_duration(151_000), "2m 31s");
    assert_eq!(human_duration(3_840_000), "1h 04m");
}

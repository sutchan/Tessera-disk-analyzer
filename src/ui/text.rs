//! Text helpers: approximate width fitting without asking the font system.

pub fn fit(text: &str, max_width: f32, font_size: f32) -> String {
    if max_width <= 2.0 {
        return String::new();
    }
    let ellipsis_width = font_size * 0.9;
    let mut width = 0.0;
    let mut out = String::new();
    for ch in text.chars() {
        if ch == '\n' || ch == '\r' {
            continue;
        }
        let ch_width = char_width(ch, font_size);
        if width + ch_width > max_width - ellipsis_width {
            out.push('…');
            return out;
        }
        out.push(ch);
        width += ch_width;
    }
    out
}

/// Approximate advance width. ASCII factors are measured from the brand face
/// (`SpaceGrotesk.ttf`, the proportional default since fonts.rs installs it):
/// lowercase 0.555, uppercase 0.625, digits 0.638, space 0.258 em. The old
/// factors came from Ubuntu-Light (lowercase 0.502) and under-counted by ~5%,
/// which let tile labels spill past their tile.
pub fn char_width(ch: char, font_size: f32) -> f32 {
    if ch.is_ascii() {
        if ch == ' ' {
            font_size * 0.26
        } else if ch.is_ascii_uppercase() {
            font_size * 0.63
        } else if ch.is_ascii_digit() {
            font_size * 0.64
        } else {
            font_size * 0.555
        }
    } else if ch as u32 >= 0x1100 {
        // CJK, Hangul, full-width punctuation and emoji are roughly square.
        font_size * 1.0
    } else {
        font_size * 0.65
    }
}

/// Truncate to `max_chars`, keeping the tail off. Used in breadcrumbs.
pub fn shorten(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let keep = max_chars.saturating_sub(1);
    let mut out: String = text.chars().take(keep).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_names_get_an_ellipsis() {
        let fitted = fit("a-very-long-file-name-that-will-not-fit.mkv", 80.0, 11.0);
        assert!(fitted.ends_with('…'));
        assert!(fitted.chars().count() < 20);
    }

    #[test]
    fn short_names_are_untouched() {
        assert_eq!(fit("a.txt", 100.0, 11.0), "a.txt");
    }

    #[test]
    fn cjk_is_counted_wider() {
        assert!(char_width('文', 11.0) > char_width('a', 11.0));
    }

    #[test]
    fn shorten_keeps_prefix() {
        assert_eq!(shorten("abcdef", 3), "ab…");
        assert_eq!(shorten("ab", 3), "ab");
    }

    #[test]
    fn ascii_factors_track_the_brand_face() {
        let size = 100.0;
        assert!((char_width('a', size) - 55.5).abs() < 0.5);
        assert!((char_width('A', size) - 63.0).abs() < 0.5);
        assert!((char_width('7', size) - 64.0).abs() < 0.5);
        assert!((char_width(' ', size) - 26.0).abs() < 0.5);
        // Digits are wider than lowercase letters in Space Grotesk.
        assert!(char_width('0', size) > char_width('o', size));
    }
}

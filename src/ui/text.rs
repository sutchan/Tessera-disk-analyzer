//! Text helpers: width fitting backed by measured Space Grotesk glyph advances.
//!
//! `fit()` is used to truncate labels before egui lays them out (tile labels,
//! path bars, status bar). Instead of coarse per-category factors, advances
//! below are sampled directly from the embedded `SpaceGrotesk.ttf` `cmap` +
//! `hmtx` tables (`unitsPerEm = 1000`, stored as milli-em). CJK / Hangul /
//! full-width glyphs come from the system CJK fallback and stay at ~1 em.

/// Measured advances for ASCII U+0020..=U+007E, in 1/1000 em.
const ASCII_ADVANCE_MILLI_EM: [u16; 95] = [
    258, 234, 388, 625, 616, 778, 610, 234, 371, 371, 512, 620, 234, 464, 234, 363, 638, 404, 606,
    603, 620, 598, 610, 568, 632, 610, 234, 234, 620, 620, 620, 581, 1031, 628, 660, 641, 662, 567,
    542, 659, 656, 236, 588, 604, 547, 858, 661, 666, 600, 666, 631, 616, 588, 664, 620, 866, 635,
    604, 578, 326, 363, 326, 620, 620, 274, 574, 646, 603, 646, 598, 444, 644, 612, 236, 238, 527,
    236, 862, 612, 620, 646, 646, 369, 528, 462, 611, 536, 808, 594, 611, 522, 418, 232, 418, 620,
];

/// Measured advances for Latin-1 Supplement U+00A0..=U+00FF, in 1/1000 em.
const LATIN1_ADVANCE_MILLI_EM: [u16; 96] = [
    258, 234, 599, 624, 620, 620, 232, 508, 402, 698, 420, 668, 620, 464, 537, 420, 376, 620, 367,
    382, 274, 620, 562, 174, 321, 246, 438, 668, 809, 823, 896, 581, 628, 628, 628, 628, 628, 628,
    835, 641, 567, 567, 567, 567, 236, 236, 236, 236, 662, 661, 666, 666, 666, 666, 666, 620, 666,
    664, 664, 664, 664, 604, 600, 618, 574, 574, 574, 574, 574, 574, 946, 603, 598, 598, 598, 598,
    236, 236, 236, 236, 614, 612, 620, 620, 620, 620, 620, 620, 620, 611, 611, 611, 611, 611, 644,
    611,
];

/// Additional Space Grotesk glyphs outside ASCII / Latin-1.
fn symbol_milli_em(ch: char) -> Option<u16> {
    Some(match ch {
        '…' => 630,       // U+2026 ellipsis
        '—' => 920,       // U+2014 em dash
        '–' => 616,       // U+2013 en dash
        '€' => 685,       // U+20AC
        '•' => 344,       // U+2022
        '→' | '←' => 800, // U+2192 / U+2190
        _ => return None,
    })
}

/// Advance width of `ch` at `font_size`, in points.
pub fn char_width(ch: char, font_size: f32) -> f32 {
    let cp = ch as u32;
    let milli_em = if (0x20..=0x7E).contains(&cp) {
        ASCII_ADVANCE_MILLI_EM[(cp - 0x20) as usize]
    } else if (0xA0..=0xFF).contains(&cp) {
        LATIN1_ADVANCE_MILLI_EM[(cp - 0xA0) as usize]
    } else if let Some(em) = symbol_milli_em(ch) {
        em
    } else if cp >= 0x1100 {
        // CJK, Hangul, full-width punctuation and emoji are roughly square.
        1000
    } else {
        // Other scripts are approximated by the font's average Latin advance.
        620
    };
    font_size * (milli_em as f32) / 1000.0
}

/// Sum of [`char_width`] over `text`.
pub fn text_width(text: &str, font_size: f32) -> f32 {
    text.chars()
        .filter(|ch| *ch != '\n' && *ch != '\r')
        .map(|ch| char_width(ch, font_size))
        .sum()
}

/// Truncate `text` to `max_width` with a measured ellipsis. Text that already
/// fits is returned untouched (no spurious ellipsis).
pub fn fit(text: &str, max_width: f32, font_size: f32) -> String {
    let ellipsis = char_width('…', font_size);
    if max_width <= ellipsis {
        return String::new();
    }
    let mut total = 0.0;
    for ch in text.chars() {
        if ch == '\n' || ch == '\r' {
            continue;
        }
        total += char_width(ch, font_size);
    }
    if total <= max_width {
        return text.to_string();
    }
    let budget = max_width - ellipsis;
    let mut width = 0.0;
    let mut out = String::new();
    for ch in text.chars() {
        if ch == '\n' || ch == '\r' {
            continue;
        }
        let ch_width = char_width(ch, font_size);
        if width + ch_width > budget {
            break;
        }
        out.push(ch);
        width += ch_width;
    }
    out.push('…');
    out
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
        assert!(text_width(&fitted, 11.0) <= 80.0 + 0.001);
    }

    #[test]
    fn short_names_are_untouched() {
        assert_eq!(fit("a.txt", 100.0, 11.0), "a.txt");
    }

    #[test]
    fn text_just_wider_than_old_conservative_budget_fits() {
        // "iii" is 3 * 0.236 = 0.708 em; a coarse 0.555 em/char estimate
        // would have truncated it at 10 pt (needs 7.08 pt < 10 pt).
        assert_eq!(fit("iii", 10.0, 10.0), "iii");
        assert_eq!(text_width("iii", 10.0), 7.08);
    }

    #[test]
    fn cjk_is_counted_wider() {
        assert!(char_width('文', 11.0) > char_width('a', 11.0));
        assert_eq!(char_width('文', 11.0), 11.0);
    }

    #[test]
    fn ascii_advances_match_measured_space_grotesk_hmtx() {
        let size = 1000.0;
        assert_eq!(char_width('a', size), 574.0);
        assert_eq!(char_width('A', size), 628.0);
        assert_eq!(char_width('7', size), 568.0);
        assert_eq!(char_width(' ', size), 258.0);
        assert_eq!(char_width('i', size), 236.0);
        assert_eq!(char_width('m', size), 862.0);
        assert_eq!(char_width('1', size), 404.0);
        assert_eq!(char_width('0', size), 638.0);
        assert_eq!(char_width('…', size), 630.0);
        assert_eq!(char_width('é', size), 598.0);
        assert_eq!(char_width('·', size), 174.0);
        assert!(char_width('m', size) > char_width('i', size) * 3.0);
    }

    #[test]
    fn shorten_keeps_prefix() {
        assert_eq!(shorten("abcdef", 3), "ab…");
        assert_eq!(shorten("ab", 3), "ab");
    }
}

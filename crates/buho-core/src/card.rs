//! Pictures that are not eyes: an icon on one display, a number or a short text on the other. Drawn page by page, like the eyes.

use buho_proto::{Icon, Text};

use crate::{font, icons};

/// 128 columns, 8 dots high, the lowest bit on top: how an SSD1306 wants it.
pub type PageData = [u8; 128];

const WIDTH: usize = 128;
const HEIGHT: usize = 64;

/// What one display shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Card {
    /// An icon in the middle.
    Icon(Icon),
    /// Up to five letters, as large as they fit.
    Text(Text),
    /// An icon on the left and letters beside it, for a robot with one display.
    Both(Icon, Text),
}

/// Where an icon and letters go, for the left and the right display.
///
/// On a pair the icon is on the robot's right display, which a person reads first, and the letters on the other.
/// On a robot with one display they share it.
pub fn place(icon: Option<Icon>, text: Option<Text>) -> [Option<Card>; 2] {
    if crate::ONE_DISPLAY {
        let card = match (icon, text) {
            (Some(icon), Some(text)) => Some(Card::Both(icon, text)),
            (Some(icon), None) => Some(Card::Icon(icon)),
            (None, text) => text.map(Card::Text),
        };
        return [card, None];
    }
    let text = text.map(Card::Text);
    match icon {
        Some(icon) => [text, Some(Card::Icon(icon))],
        None => [text.clone(), text],
    }
}

/// A number as text: 1000 and more is `999+`.
pub fn number(n: u32) -> Text {
    let mut t = Text::new();
    let _ = if n > 999 {
        t.push_str("999+").map_err(|_| core::fmt::Error)
    } else {
        core::fmt::Write::write_fmt(&mut t, format_args!("{n}"))
    };
    t
}

/// Width of the icon's part of a display that it shares with letters.
const ICON_PART: usize = 56;

/// Dots per dot of the font, so that `letters` fill what is left beside an icon.
const fn scale_beside(letters: usize) -> usize {
    match letters {
        0..=2 => 5,
        3 => 4,
        4 => 3,
        _ => 2,
    }
}

/// Dots per dot of the font, so that `letters` fill the display.
const fn scale(letters: usize) -> usize {
    match letters {
        0..=2 => 8,
        3 => 7,
        4 => 5,
        _ => 4,
    }
}

impl Card {
    /// Draws page `page` into `out`.
    pub fn draw_page(&self, page: u8, out: &mut PageData) {
        out.fill(0);
        let top = usize::from(page) * 8;
        match self {
            Self::Icon(icon) => {
                const K: usize = 3;
                let (x0, y0) = ((WIDTH - 16 * K) / 2, (HEIGHT - 16 * K) / 2);
                let rows = icons::rows(*icon);
                dots(out, top, x0, y0, K, 16, 16, |x, y| rows[y] >> (15 - x) & 1 == 1);
            }
            Self::Text(text) => letters(out, top, text, scale(text.len()), 0, WIDTH),
            Self::Both(icon, text) => {
                const K: usize = 3;
                let rows = icons::rows(*icon);
                dots(out, top, (ICON_PART - 16 * K) / 2, (HEIGHT - 16 * K) / 2, K, 16, 16, |x, y| {
                    rows[y] >> (15 - x) & 1 == 1
                });
                letters(out, top, text, scale_beside(text.len()), ICON_PART, WIDTH - ICON_PART);
            }
        }
    }
}

/// Draws `text` with `k` dots for each dot of the font, in the middle of the part that begins at `left`.
fn letters(out: &mut PageData, top: usize, text: &Text, k: usize, left: usize, part: usize) {
    let width = (text.len() * 6).saturating_sub(1) * k;
    let (x0, y0) = (left + (part - width.min(part)) / 2, (HEIGHT - 7 * k) / 2);
    for (i, c) in text.chars().enumerate() {
        let Some(rows) = font::glyph(c) else { continue };
        dots(out, top, x0 + i * 6 * k, y0, k, 5, 7, |x, y| rows[y] >> (4 - x) & 1 == 1);
    }
}

/// Draws a small picture `k` times as large into the eight rows from `top`.
#[allow(clippy::too_many_arguments)]
fn dots(
    out: &mut PageData,
    top: usize,
    x0: usize,
    y0: usize,
    k: usize,
    w: usize,
    h: usize,
    lit: impl Fn(usize, usize) -> bool,
) {
    for bit in 0..8 {
        let y = top + bit;
        if y < y0 || y >= y0 + h * k {
            continue;
        }
        for x in 0..w * k {
            if x0 + x < WIDTH && lit(x / k, (y - y0) / k) {
                out[x0 + x] |= 1 << bit;
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use buho_proto::MARKS;

    fn lit(card: &Card) -> (u32, bool) {
        let (mut n, mut edge) = (0, false);
        let mut page = [0; 128];
        for p in 0..8 {
            card.draw_page(p, &mut page);
            n += page.iter().map(|b| b.count_ones()).sum::<u32>();
            edge |= page[0] != 0 || page[127] != 0;
        }
        (n, edge)
    }

    #[test]
    fn every_letter_of_the_protocol_can_be_drawn() {
        for c in ('0'..='9').chain('a'..='z').chain('A'..='Z').chain(MARKS.chars()) {
            assert!(font::glyph(c).is_some(), "{c:?}");
        }
    }

    #[test]
    fn every_icon_and_length_fits() {
        for &icon in Icon::ALL {
            let (n, edge) = lit(&Card::Icon(icon));
            assert!(n > 200 && !edge, "{icon:?} {n}");
        }
        for t in ["8", "88", "888", "8888", "88888"] {
            let (n, edge) = lit(&Card::Text(Text::try_from(t).unwrap()));
            assert!(n > 1000 && !edge, "{t} {n}");
        }
    }

    #[test]
    fn an_icon_and_letters_share_one_display() {
        for &icon in Icon::ALL {
            for t in ["8", "88", "888", "8888", "88888"] {
                let card = Card::Both(icon, Text::try_from(t).unwrap());
                let (mut left, mut right, mut edge) = (0u32, 0u32, false);
                let mut page = [0; 128];
                for p in 0..8 {
                    card.draw_page(p, &mut page);
                    left += page[..ICON_PART].iter().map(|b| b.count_ones()).sum::<u32>();
                    right += page[ICON_PART..].iter().map(|b| b.count_ones()).sum::<u32>();
                    // Nothing touches the rim, and nothing of one part lies in the other.
                    edge |= [0, ICON_PART - 1, ICON_PART, WIDTH - 1].iter().any(|&column| page[column] != 0);
                }
                assert!(left > 200 && right > 150 && !edge, "{icon:?} with {t}: {left} and {right}");
            }
        }
    }

    #[test]
    fn numbers() {
        let texts = [0, 7, 42, 999, 1000, 9999].map(number);
        assert_eq!(texts.each_ref().map(|t| t.as_str()), ["0", "7", "42", "999", "999+", "999+"]);
    }
}

//! F154a: the one-line seat header: its words whole beside its pills at every card width of a full select.

use super::super::super::super::glyph_sheet::glyphs;
use super::super::super::pointer::tests::text_with_mods;
use super::super::super::{Anchor, Grid};
use super::*;

/// Four players' columns at 16:9 and 4:3, two's at 16:9: what the seat's words are, with each side pill.
#[test]
fn the_seats_words_are_whole_beside_the_pills() {
    let text = Text { glyphs: glyphs().map.clone(), ..text_with_mods(0) };
    let pad = legend::dev_style(None);
    let sides: [(&str, Option<(legend::Style, u8)>); 5] = [("", None), ("Leave", None), ("Leave", Some((pad, 1))), ("Swap teams", Some((pad, MODE_GLYPH))), ("Remove", Some((pad, MODE_GLYPH)))];
    for (aspect, n) in [(16.0 / 9.0, 2), (16.0 / 9.0, 4), (4.0 / 3.0, 4)] {
        let head = columns(Grid::fit(aspect).view, n).parts(0).head;
        assert!(head[3] <= 36.0 * PY + 1e-3, "slim: {head:?}");
        for words in ["Keyboard", "Controller 4", "COM - Lv 5", "< Pro - All-court >"] {
            // online a player's own card has their device's icons after the words
            for ((side, glyph), tail) in sides.into_iter().flat_map(|s| [(s, 0.0), (s, super::super::card::ICONS_W * PX)]) {
                let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
                let naming = (words.starts_with(['K', 'C']) && !words.starts_with("COM")).then_some((None, "N"));
                let line = seat_band(&mut d, &seat(0), head, true, 3, None, words, "", side, glyph, false, naming, tail);
                let at = format!("{aspect} {n}P {words:?} {side:?} {tail}");
                assert!(line.right - line.left >= d.width(words, LINE_MIN * PY) - 1e-3, "{at}: cut: {line:?}");
                // everything right of the words' start that isn't the words is a pill's: clear of them, in the header
                let pills = d.out.iter().filter(|q| q.tex != Tex::Font && q.dst[2] < head[2] * 0.9);
                for q in pills {
                    assert!(q.dst[0] >= line.right + tail - 1e-3 && q.dst[0] + q.dst[2] <= head[0] + head[2], "{at}: a pill {:?} on the words {line:?}", q.dst);
                }
            }
        }
    }
}

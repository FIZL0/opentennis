//! B1099: the Ladder page (a run in progress) at every Menu Size: the card's lines under the two players (wins so
//! far, the rules, "Last:", the climb, "Best run") all show above the Play match / Give up run buttons, none drawn
//! under them, on a wide phone, a 16:9 screen, a 4:3 one and an upright phone.

use super::super::pointer::Act;
use super::super::pointer::tests::text_with_mods;
use super::super::{Anchor, Grid};
use super::*;

fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

fn inside(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] >= b[0] - 0.5 && a[1] >= b[1] - 0.5 && a[0] + a[2] <= b[0] + b[2] + 0.5 && a[1] + a[3] <= b[1] + b[3] + 0.5
}

#[test]
fn b1099_ladder_lines_clear_the_buttons_at_every_menu_size() {
    set_ranks(&super::tests::ranks());
    let text = text_with_mods(0);
    let mut bad = Vec::new();
    for aspect in [19.5 / 9.0, 16.0 / 9.0, 4.0 / 3.0, 9.0 / 19.5] {
        for k in [0.5, 1.0, 1.2, 1.3, 1.5] {
            for page in ["gauntlet-ladder", "gauntlet-ladder-doubles", "gauntlet-ladder-rules", "gauntlet-ladder-doubles-rules"] {
                let mut m = Menu { grid: Grid::fit_at(aspect, k), ..Menu::default() };
                step::sample(&mut m, page);
                assert_eq!(m.gauntlet.page, Page::Ladder);
                let at = format!("{aspect:.2} at {k} {page}");
                let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
                layout(&mut d, &m, 0.0);
                // the two buttons: Play match (row 0) and Give up run (row 1)
                let buttons: Vec<[f32; 4]> = d.hits.iter().filter(|h| matches!(h.act, Act::Row(0 | 1, _))).map(|h| h.rect).collect();
                assert_eq!(buttons.len(), 2, "{at}: two buttons");
                let under = d.out.iter().filter(|q| q.tex == Tex::Font).find_map(|q| buttons.iter().find(|&&b| !inside(q.dst, b) && overlaps(q.dst, b)).map(|b| (q.dst, *b)));
                if let Some((q, b)) = under {
                    bad.push(format!("{at}: a letter at {q:?} runs under the button {b:?}"));
                }
                // the card's last line (Best run, drawn just before the buttons) shows whole, not cut by the scroll
                let first_button = d.out.iter().position(|q| q.tex == Tex::Font && buttons.iter().any(|&b| inside(q.dst, b))).expect("button words");
                let last = d.out[..first_button].iter().rev().find(|q| q.tex == Tex::Font).expect("the card's lines");
                if (last.dst[3] - 19.5).abs() > 0.01 {
                    bad.push(format!("{at}: Best run's last letter is cut to {:?}", last.dst));
                }
                // with the cursor on your card or team line (a local run's row 2), it still takes a whole tap, clear of the buttons
                if !m.gauntlet.team {
                    m.sel = 2;
                    let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
                    layout(&mut d, &m, 0.0);
                    match d.hits.iter().find(|h| matches!(h.act, Act::Row(2, _))) {
                        Some(h) if buttons.iter().all(|&b| !overlaps(h.rect, b)) && h.rect[3] >= 21.5 => {}
                        h => bad.push(format!("{at}: your card's tap {:?} with the cursor on it", h.map(|h| h.rect))),
                    }
                }
                // and the buttons are on screen: above the legend
                let (_, foot) = home::span(&m.grid);
                for &b in &buttons {
                    assert!(b[1] + b[3] <= foot + 0.5, "{at}: button {b:?} under the legend at {foot}");
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

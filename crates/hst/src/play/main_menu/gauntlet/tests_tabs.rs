//! F111: a local run's Setup and Ladder under the Singles / Doubles tabs, one layout for both: the tabs in the same
//! place on every page (the other one a tap target for □), each saying what waits on it; L1 / R1 pick a format; your
//! card on the Ladder opens the character select (no Characters hint).

use super::super::{Anchor, Grid, Text};
use super::*;

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut p = Press::default();
    f(&mut p);
    p
}

/// The hits a page draws.
fn hits(m: &Menu) -> Vec<pointer::Hit> {
    let text = Text { msg: Vec::new(), glyphs: default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    layout(&mut d, m, 0.0);
    d.hits
}

fn tab_hit(m: &Menu) -> Option<[f32; 4]> {
    hits(m).into_iter().find(|h| matches!(h.act, pointer::Act::Press(p) if p.page)).map(|h| h.rect)
}

#[test]
fn tabs_say_what_waits() {
    let l = ladder(&super::tests::ranks());
    let mut r = Run::new(&l, 2, Some(Char::Disc(0)), 4, 1);
    assert_eq!(page::tab_words(false, Some(&r)), "Singles - Match 1");
    r.won(&l, [4, 2]);
    assert_eq!(page::tab_words(true, Some(&r)), "Doubles - Match 2");
    assert_eq!(page::tab_words(true, None), "Doubles - New");
}

#[test]
fn one_layout_for_both_formats_and_pages() {
    for a in [4.0 / 3.0, 16.0 / 9.0, 9.0 / 16.0] {
        let mut setup = Menu { grid: Grid::fit(a), ..Menu::default() };
        step::sample(&mut setup, "gauntlet-setup");
        assert_eq!(setup.gauntlet.page, Page::Setup);
        let mut ladder = Menu { grid: Grid::fit(a), ..Menu::default() };
        step::sample(&mut ladder, "gauntlet-ladder");
        assert_eq!(ladder.gauntlet.page, Page::Ladder);
        let mut doubles = Menu { grid: Grid::fit(a), ..Menu::default() };
        step::sample(&mut doubles, "gauntlet-ladder-doubles");
        // singles shown: the Doubles tab is the tap target, in the same place on Setup and the Ladder
        let (s, l) = (tab_hit(&setup).expect("a tab"), tab_hit(&ladder).expect("a tab"));
        assert_eq!(s, l, "{a}: the tabs stay put between the pages");
        // doubles shown: the Singles tab, left of where Doubles' was, on the same line
        let d = tab_hit(&doubles).expect("a tab");
        assert!(d[0] < l[0] && d[1] == l[1], "{a}: {d:?} {l:?}");
        // no Characters pill: Select isn't a tap target; your card is (row 2), singles and doubles
        for m in [&setup, &ladder, &doubles] {
            let h = hits(m);
            assert!(!h.iter().any(|h| matches!(h.act, pointer::Act::Press(p) if p.hand)), "{a}: a Select pill");
        }
        for m in [&ladder, &doubles] {
            assert!(hits(m).iter().any(|h| h.act == pointer::Act::Row(2, pointer::OK)), "{a}: your card can't be tapped");
        }
    }
}

#[test]
fn shoulders_and_square_switch_format() {
    let mut m = Menu::default();
    step::sample(&mut m, "gauntlet-setup");
    m.screen = Screen::Gauntlet;
    m.step(Dev::Keys, press(|p| p.next = true));
    assert!(m.gauntlet.doubles, "R1: Doubles");
    m.step(Dev::Keys, press(|p| p.next = true));
    assert!(m.gauntlet.doubles, "R1 again: stays");
    m.step(Dev::Keys, press(|p| p.prev = true));
    assert!(!m.gauntlet.doubles, "L1: Singles");
    m.step(Dev::Keys, press(|p| p.page = true));
    assert!(m.gauntlet.doubles, "□: the other");
}

#[test]
fn your_card_changes_characters() {
    let mut m = Menu::default();
    step::sample(&mut m, "gauntlet-ladder");
    m.screen = Screen::Gauntlet;
    m.sel = 0;
    m.step(Dev::Keys, press(|p| p.up = true));
    assert_eq!(m.sel, 2, "↑ from Play: your card");
    assert!(m.gauntlet_legend().contains(&(super::super::legend::Act::Ok, "Change characters")));
    m.step(Dev::Keys, press(|p| p.down = true));
    assert_eq!(m.sel, 0, "↓: back to Play");
    m.step(Dev::Keys, press(|p| p.up = true));
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert_eq!(m.screen, Screen::Chars, "✕ on your card: the character select");
}

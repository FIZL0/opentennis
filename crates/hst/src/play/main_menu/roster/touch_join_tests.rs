//! F135b: on touch (the menus worked by taps alone) the join lines show no button art: the roster's open cards once the
//! screen sits, the controllers screen's free seats and the Clubhouse's next-seat tile.

use super::super::super::super::controls::Bindings;
use super::super::super::{Dev, Grid, Menu, Screen, Tex, drawn};
use super::super::super::title_bar::with_taps;
use super::*;

const ASPECTS: [f32; 2] = [19.5 / 9.0, 4.0 / 3.0];

/// The pad or keyboard button art of a join line and the tabs' L1 / R1 that `m` draws at `aspect`, taps only or not (not
/// the key art on other pills: B1072's, outside this check).
fn buttons(m: &Menu, aspect: f32, taps: bool) -> usize {
    let text = super::super::super::pointer::tests::text_with_mods(0);
    let m = Menu { grid: Grid::fit(aspect), ..m.clone() };
    let d = with_taps(taps, || drawn(&m, &text, &Bindings::default(), &[], 0, 0.0));
    d.out.iter().filter(|q| matches!(q.tex, Tex::Button(_) | Tex::Glyph(_, 5 | 6))).count()
}

#[test]
fn the_roster_with_1p_seated_says_tap_to_add_cpu_on_touch() {
    let m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], ..Menu::default() };
    assert!(m.add_com_slot(1), "seat 2 is an open Add CPU card");
    with_taps(true, || {
        assert!(touch_seated(&m) && !tap_joins(&m));
        assert_eq!(touch_join_words(&m, true), Some("Tap to add CPU"));
        assert_eq!(touch_join_words(&m, false), Some("Connect a controller to join"));
    });
    // off touch the cards keep their button lines
    with_taps(false, || assert_eq!(touch_join_words(&m, true), None));
    // no seat yet: "Tap to join" (F135), not these words
    let none = Menu { screen: Screen::Chars, ..Menu::default() };
    with_taps(true, || assert_eq!(touch_join_words(&none, false), None));
    for aspect in ASPECTS {
        // off touch: the "✕ Add CPU" lines
        assert!(buttons(&m, aspect, false) > 0, "{aspect}: the check sees no Add CPU button off touch");
        assert_eq!(buttons(&m, aspect, true), 0, "{aspect}: a button glyph on the touch roster");
    }
}

#[test]
fn the_roster_add_cpu_card_still_adds_a_computer_on_a_tap() {
    let text = super::super::super::pointer::tests::text_with_mods(0);
    let m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], ..Menu::default() };
    for aspect in ASPECTS {
        let m = Menu { grid: Grid::fit(aspect), ..m.clone() };
        let d = with_taps(true, || drawn(&m, &text, &Bindings::default(), &[], 0, 0.0));
        assert!(d.hits.iter().any(|h| h.act == pointer::Act::Grid(1)), "{aspect}: the open card takes no tap");
    }
}

#[test]
fn the_controllers_screen_shows_no_join_button_on_touch() {
    let seated = Menu { screen: Screen::Assign, seats: [Some(Dev::Keys), None, None, None], ..Menu::default() };
    with_taps(true, || assert_eq!(super::super::super::assign::touch_join_role(&seated, 1), Some("Controller joins")));
    with_taps(false, || assert_eq!(super::super::super::assign::touch_join_role(&seated, 1), None));
    // the keyboard gave up its seat (and drives the screen): a tap on a free card takes it
    let mut free = Menu { screen: Screen::Assign, seats: [None; 4], ..Menu::default() };
    free.assign_lead = Some(Dev::Keys);
    with_taps(true, || assert_eq!(super::super::super::assign::touch_join_role(&free, 0), Some("Tap to join")));
    for aspect in ASPECTS {
        // off touch the free card shows the keyboard's Enter that joins
        assert!(buttons(&free, aspect, false) > 0, "{aspect}: the check sees no button art off touch");
    }
    for m in [&seated, &free] {
        for aspect in ASPECTS {
            assert_eq!(buttons(m, aspect, true), 0, "{aspect}: a button glyph on the touch controllers screen");
        }
    }
}

#[test]
fn the_clubhouse_and_settings_show_no_button_art_on_touch() {
    let keys = [Some(Dev::Keys), None, None, None];
    let settings = Menu { screen: Screen::Display, seats: keys, ..Menu::default() };
    for aspect in ASPECTS {
        // off touch the tabs have their L1 / R1
        assert!(buttons(&settings, aspect, false) > 0, "{aspect}: the check sees no L1 / R1 off touch");
    }
    for m in [Menu { screen: Screen::Main, ..Menu::default() }, Menu { screen: Screen::Display, seats: keys, ..Menu::default() }] {
        for aspect in ASPECTS {
            assert_eq!(buttons(&m, aspect, true), 0, "{:?} {aspect}: a button glyph on touch", m.screen);
        }
    }
}

#[test]
fn a_computer_cards_join_bar_has_no_button_on_touch() {
    let text = super::super::super::pointer::tests::text_with_mods(0);
    for taps in [false, true] {
        let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: super::super::super::super::widescreen::Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
        with_taps(taps, || join_bar(&mut d, legend::Style::Ps, [100.0, 100.0, 300.0, 200.0]));
        let n = d.out.iter().filter(|q| matches!(q.tex, Tex::Button(_))).count();
        assert_eq!(n, usize::from(!taps), "taps {taps}: the ✕ shows only off touch");
        assert!(d.out.len() > 3, "taps {taps}: the bar and its words are drawn");
    }
}

//! Menu tests: the Tournament setup page (B801b): typing a name leaves the list where it is; the rules are Settings
//! rows, stepped by ← → and by their stepper's halves.
use super::super::tour::Line;
use super::*;

/// The setup as drawn, up to the on-screen keys' dimming (the page under the popup).
fn page_under_keys(m: &Menu) -> Vec<Quad> {
    let t = pointer::tests::text_with_mods(0);
    let out = drawn(m, &t, &Bindings::default(), &[], 0, 0.0).out;
    let dim = out.iter().position(|q| q.tex == Tex::Solid && q.alpha == 70.0 && q.dst == [0.0, 0.0, 640.0, 448.0]).expect("the keys' dimming");
    out[..dim].to_vec()
}

/// A long setup (16 names, scrolled) typing a new name on the on-screen keys: moving round the keys, typing and
/// deleting leave the list (and everything else under the keys) as it was; the list keeps the typed line in view.
#[test]
fn typing_leaves_the_scroll() {
    let mut m = Menu::default();
    super::tour::sample(&mut m, "tour-big");
    (m.screen, m.tour.page, m.tour.cup) = (Screen::Tournament, super::tour::Page::Setup, None);
    // a line near the foot (the list scrolled to it), its name being typed on the keys (as a pad or touch opens them)
    let row = m.tour_lines().iter().position(|l| *l == Line::Name(15)).unwrap();
    (m.tour.row_back, m.sel, m.tour.typing) = (row, osk::START, Some((15, String::new(), true)));
    assert_eq!(super::tour_screen::list_row(&m), row);
    let before = page_under_keys(&m);
    for k in [press(|p| &mut p.down), press(|p| &mut p.down), press(|p| &mut p.down), press(|p| &mut p.right), pointer::OK, press(|p| &mut p.up), pointer::OK, press(|p| &mut p.page)] {
        m.step(Dev::Keys, k);
        assert!(m.tour.typing.is_some());
        assert_eq!(super::tour_screen::list_row(&m), row);
        assert_eq!(page_under_keys(&m), before, "the page moved under the keys at key {}", m.sel);
    }
}

/// ← → step the rule under the cursor; a tap on its stepper's right half steps it on, the left half back.
#[test]
fn left_right_step_a_rule() {
    let mut m = Menu::default();
    super::tour::sample(&mut m, "tour-setup");
    m.screen = Screen::Tournament;
    let sets = m.tour_lines().iter().position(|l| *l == Line::Sets).unwrap();
    m.sel = sets;
    let was = m.tour.entry.rules.sets;
    m.step(Dev::Keys, press(|p| &mut p.right));
    let next = m.tour.entry.rules.sets;
    assert_ne!(next, was, "→ steps Sets");
    m.step(Dev::Keys, press(|p| &mut p.left));
    assert_eq!(m.tour.entry.rules.sets, was, "← steps it back");
    // the pointer: the row's stepper halves
    let halves: Vec<_> = pointer::tests::hits(&m).0.into_iter().filter(|h| matches!(h.act, pointer::Act::Row(r, k) if r == sets && (k.left || k.right))).collect();
    assert_eq!(halves.len(), 2, "the stepper's two halves");
    let right = halves.iter().find(|h| matches!(h.act, pointer::Act::Row(_, k) if k.right)).unwrap();
    m.sel = 0;
    m.point(Dev::Keys, right.act, true);
    assert_eq!((m.sel, m.tour.entry.rules.sets), (sets, next), "a tap on > picks the row and steps it");
    let left = halves.iter().find(|h| matches!(h.act, pointer::Act::Row(_, k) if k.left)).unwrap();
    m.point(Dev::Keys, left.act, true);
    assert_eq!(m.tour.entry.rules.sets, was);
}

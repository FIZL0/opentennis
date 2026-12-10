//! F142: after a lost Challenge match that Make it easier would change, the result page asks Next time: Make it
//! easier / Keep it as set, the hand on Keep it as set; the answer is saved per match and sets how the next try plays.

use super::super::pointer::{self, Act};
use super::super::{Anchor, Dev, Draw, Effect, Grid, Menu, Press, Screen, Text};
use super::tests::menu;
use super::{NEXT_TIME, Page, State, layout};
use crate::play::match_stats::next::Next;
use bevy::prelude::default;

/// Match 3 (beginners only, markers off) open and lost `n` times, the last one just now: the result page up.
fn lost(n: usize) -> (Menu, Vec<Effect>) {
    let mut out = Vec::new();
    let mut m = menu();
    m.challenge_open(&mut out);
    m.challenge.progress.as_mut().unwrap().states[3] = State::Seen;
    for _ in 0..n {
        m.challenge.at = 3;
        m.challenge_start(&mut out);
        assert!(m.challenge.playing);
        m.challenge.playing = false;
        out.clear();
        m.challenge_record(Some((1, vec![[1, 4]])), &mut out);
    }
    assert_eq!((m.screen, m.challenge.page), (Screen::Challenge, Page::Result));
    (m, out)
}

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut p = Press::default();
    f(&mut p);
    p
}

/// The rules the next try of match 3 starts with: (grade limit, markers off).
fn next_try(m: &mut Menu) -> (Option<u8>, bool) {
    let t = m.challenge.table.clone();
    let s = m.challenge.progress.as_mut().unwrap().setup(&t, 3, |_| 0);
    (s.grade, s.markers_off)
}

#[test]
fn challenge_next_time_keep_it_as_set() {
    let (mut m, out) = lost(1);
    let d = m.challenge.done.clone().unwrap();
    assert!(d.ask);
    assert_eq!(m.sel, 1, "the hand starts on Keep it as set");
    assert!(out.contains(&Effect::ChallengeSave));
    assert_eq!(NEXT_TIME, ["Make it easier", "Keep it as set"]);
    let out = m.step(Dev::Keys, press(|p| p.ok = true));
    assert!(out.contains(&Effect::ChallengeSave));
    let p = m.challenge.prog().unwrap();
    assert!(p.kept(3) && !m.challenge.done.as_ref().unwrap().ask);
    assert_eq!((m.challenge.page, m.sel), (Page::Result, 0), "then Try Again / Match list");
    assert_eq!(next_try(&mut m), (Some(0), true), "full strength: its rules");
    // Try Again: the roster for it
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert_eq!(m.screen, Screen::Chars);
    // lost again: asked again, still on Keep it as set
    let (m, _) = lost(2);
    assert!(m.challenge.done.as_ref().unwrap().ask);
    assert_eq!(m.sel, 1);
}

#[test]
fn challenge_next_time_make_it_easier() {
    let (mut m, _) = lost(1);
    m.step(Dev::Keys, press(|p| p.left = true));
    assert_eq!(m.sel, 0);
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert!(!m.challenge.prog().unwrap().kept(3));
    assert_eq!(next_try(&mut m), (None, false), "the original's help: rules lifted");
    // a match Make it easier wouldn't change (match 0: no rules, lost once) isn't asked
    let mut out = Vec::new();
    let mut m = menu();
    m.challenge_open(&mut out);
    m.challenge_start(&mut out);
    m.challenge.playing = false;
    m.challenge_record(Some((1, vec![[1, 4]])), &mut out);
    assert!(!m.challenge.done.as_ref().unwrap().ask);
    assert_eq!(m.sel, 0);
}

/// The end-of-match menu's Try Again or Return to the Menu waits for the answer; Back leaves for the list unanswered.
#[test]
fn challenge_next_time_holds_the_end_menu_pick() {
    let (mut m, _) = lost(1);
    m.challenge.after_ask = Some(Next::TryAgain);
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert_eq!((m.screen, m.challenge.after_ask), (Screen::Chars, None));
    assert!(m.challenge.prog().unwrap().kept(3));

    let (mut m, _) = lost(1);
    m.challenge.after_ask = Some(Next::Menu);
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert_eq!(m.screen, Screen::Main);

    // Back with a held Try Again: the roster, the choice left as it was
    let (mut m, _) = lost(1);
    m.challenge.after_ask = Some(Next::TryAgain);
    m.step(Dev::Keys, press(|p| p.back = true));
    assert_eq!(m.screen, Screen::Chars);
    assert!(!m.challenge.prog().unwrap().kept(3));

    let (mut m, _) = lost(1);
    m.step(Dev::Keys, press(|p| p.back = true));
    assert_eq!((m.challenge.page, m.challenge.done.is_none()), (Page::List, true));
    assert!(!m.challenge.prog().unwrap().kept(3));
}

/// The question laid out at any shape: inside the view, both buttons hit, the box no taller than its contents.
#[test]
fn challenge_next_time_on_every_shape() {
    let text = Text { msg: Vec::new(), glyphs: default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    for (aspect, k) in [(4.0 / 3.0, 1.0), (390.0 / 844.0, 1.0), (16.0 / 9.0, 1.0), (21.0 / 9.0, 1.5), (4.0 / 3.0, 1.5)] {
        let (mut m, _) = lost(1);
        m.grid = Grid::fit_at(aspect, k);
        let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
        layout(&mut d, &m, 0.0);
        let [l, t, r, b] = m.grid.view;
        let inside = |[x, y, w, h]: [f32; 4]| x >= l - 0.5 && y >= t - 0.5 && x + w <= r + 0.5 && y + h <= b + 0.5;
        let rows: Vec<_> = d.hits.iter().filter(|h| inside(h.rect) && h.rect[3] == 32.0).collect();
        assert_eq!(rows.len(), 2, "{aspect} {k}: the two buttons");
        // the menu's normal pill hits: a click or tap on either picks it (pad, mouse and touch share them)
        for (i, h) in rows.iter().enumerate() {
            assert_eq!(h.act, Act::Row(i, pointer::OK), "{aspect} {k}");
        }
        // no empty band: the smallest box around both buttons (the page's) ends under them and holds just its words
        let (a, z) = (rows[0].rect, rows[1].rect);
        let holds = |[x, y, w, h]: [f32; 4]| x <= a[0] && y <= a[1] && x + w >= z[0] + z[2] && y + h >= z[1] + z[3];
        let page = d.out.iter().filter(|q| q.anchor == Anchor::Centre && q.round.iter().any(|&r| r > 0.0) && holds(q.dst)).map(|q| q.dst).min_by(|p, q| (p[2] * p[3]).total_cmp(&(q[2] * q[3])));
        let [_, py, _, ph] = page.unwrap_or_else(|| panic!("{aspect} {k}: no box"));
        assert!(py + ph - (a[1] + 32.0) < 30.0 && ph < 260.0, "{aspect} {k}: box {py} {ph}, buttons at {}", a[1]);
    }
}

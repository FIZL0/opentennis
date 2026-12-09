//! B1072: every menu pill a button also presses shows that button's key (the device's own: a pad's face button or
//! the keyboard's key), as the legend does.

use super::super::{Menu, Screen, Tex, pointer};

/// The screen `m` draws, its key glyphs (`Tex::Glyph` quads) and its hits.
fn drawn(m: &Menu) -> (Vec<[f32; 4]>, Vec<pointer::Hit>) {
    let t = crate::play::main_menu::pointer::tests::text_with_mods(0);
    let d = crate::play::main_menu::drawn(m, &t, &Default::default(), &[], 0, 0.0);
    let glyphs = d.out.iter().filter(|q| matches!(q.tex, Tex::Glyph(..))).map(|q| q.dst).collect();
    (glyphs, d.hits)
}

fn inside(g: [f32; 4], r: [f32; 4]) -> bool {
    g[0] >= r[0] - 0.5 && g[1] >= r[1] - 0.5 && g[0] + g[2] <= r[0] + r[2] + 0.5 && g[1] + g[3] <= r[1] + r[3] + 0.5
}

/// A key glyph sits inside each of `rects`.
fn keyed(tag: &str, glyphs: &[[f32; 4]], rects: &[[f32; 4]]) {
    assert!(!rects.is_empty(), "{tag}: no pill");
    for r in rects {
        assert!(glyphs.iter().any(|g| inside(*g, *r)), "{tag}: pill {r:?} has no key glyph");
    }
}

/// No key glyph sits inside any of `rects` (a pill only the cursor's ✕ presses).
fn unkeyed(tag: &str, glyphs: &[[f32; 4]], rects: &[[f32; 4]]) {
    assert!(!rects.is_empty(), "{tag}: no pill");
    for r in rects {
        assert!(!glyphs.iter().any(|g| inside(*g, *r)), "{tag}: pill {r:?} has a key glyph");
    }
}

/// The hits whose tap is a button's press (△, □, Select, L3, ○, Start); not the title tab's Back (the screen's title,
/// not a pill: `Draw::title_bar`'s hit hangs from past the window's top left).
fn pressed(hits: &[pointer::Hit]) -> Vec<[f32; 4]> {
    hits.iter().filter(|h| super::tap_glyph(h.act).is_some() && h.rect[..2] != [-30.0, -30.0]).map(|h| h.rect).collect()
}

/// The pills of `hits` tapping row `i`.
fn row(hits: &[pointer::Hit], i: usize) -> Vec<[f32; 4]> {
    hits.iter().filter(|h| matches!(h.act, pointer::Act::Row(k, _) if k == i)).map(|h| h.rect).collect()
}

/// Continue's Delete pill on the top bar (the bug): its △ key shows, at several aspects; and Keep's ○ in the
/// confirm.
#[test]
fn continue_delete_shows_its_key() {
    for aspect in [9.0 / 19.5, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0] {
        let _lock = super::super::continue_screen::tests::hosted_save_lock();
        let mut m = super::super::continue_screen::tests::with_saves(3);
        m.saved.open = true;
        m.grid = super::super::Grid::fit(aspect);
        let (g, hits) = drawn(&m);
        keyed(&format!("continue {aspect}"), &g, &pressed(&hits));
        m.saved.ask = Some(1);
        let (g, hits) = drawn(&m);
        let keep: Vec<_> = hits.iter().filter(|h| matches!(h.act, pointer::Act::Press(k) if k.right && k.ok)).map(|h| h.rect).collect();
        keyed(&format!("keep {aspect}"), &g, &keep);
    }
}

/// Join by code's Back, Delete and Join keys and its Join button; the relay page's Delete and Back.
#[test]
fn online_pills_show_their_keys() {
    for aspect in [9.0 / 19.5, 4.0 / 3.0, 16.0 / 9.0] {
        let mut m = Menu { screen: Screen::Code, ..Default::default() };
        m.grid = super::super::Grid::fit(aspect);
        m.net.entry = "AB23".into();
        let (g, hits) = drawn(&m);
        keyed(&format!("code back {aspect}"), &g, &pressed(&hits));
        let keys = super::super::osk::SPACE;
        keyed(&format!("code delete / join {aspect}"), &g, &[row(&hits, keys + 1), row(&hits, keys + 3)].concat());
        m.net.url = true;
        m.net.entry = "https://relay.example.org".into();
        let (g, hits) = drawn(&m);
        let n = m.keys().len();
        keyed(&format!("relay delete / back {aspect}"), &g, &[row(&hits, n), row(&hits, n + 3)].concat());
        // B1072a: Paste and Save have no button of their own (✕ on them only): no key
        unkeyed(&format!("relay paste / save {aspect}"), &g, &[row(&hits, n + 1), row(&hits, n + 2)].concat());
    }
}

/// The Names typer's Back (○ / Esc) and OK (Start / Enter: a pad's Start and the keyboard's Enter finish the name)
/// show their keys, for a keyboard's seat and a pad's.
#[test]
fn names_typer_shows_its_keys() {
    let pad = super::super::Dev::Pad(bevy::prelude::Entity::from_raw_u32(9).unwrap());
    for aspect in [9.0 / 19.5, 4.0 / 3.0, 16.0 / 9.0] {
        for (p, dev) in [(0, super::super::Dev::Keys), (1, pad)] {
            let mut m = Menu { screen: Screen::Chars, seats: [Some(super::super::Dev::Keys), Some(pad), None, None], ..Default::default() };
            m.grid = super::super::Grid::fit(aspect);
            m.names.demo(p, dev, true);
            let (g, hits) = drawn(&m);
            // the typer's buttons, drawn last: Back, Caps, OK
            let mine: Vec<_> = hits.iter().filter(|h| matches!(h.act, pointer::Act::Name(q, i) if q == p && i != usize::MAX)).map(|h| h.rect).collect();
            assert!(mine.len() > 3, "names {p} {aspect}: no typer");
            let n = mine.len();
            keyed(&format!("names back {p} {aspect}"), &g, &[mine[n - 3]]);
            keyed(&format!("names ok {p} {aspect}"), &g, &[mine[n - 1]]);
            // Caps has no button of its own: no key
            unkeyed(&format!("names caps {p} {aspect}"), &g, &[mine[n - 2]]);
        }
    }
}

/// The keyboard pop-up's Delete (□ / Tab) and Done (Start / Enter) show their keys.
#[test]
fn keyboard_popup_shows_its_keys() {
    for aspect in [9.0 / 19.5, 4.0 / 3.0, 16.0 / 9.0] {
        let mut m = Menu { screen: Screen::Code, ..Default::default() };
        m.grid = super::super::Grid::fit(aspect);
        m.net.naming = true;
        m.net.entry = "Ann".into();
        let (g, hits) = drawn(&m);
        use super::super::osk::{DONE, SPACE};
        keyed(&format!("osk delete / done {aspect}"), &g, &[row(&hits, SPACE + 1), row(&hits, DONE)].concat());
    }
}

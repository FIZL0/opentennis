//! B830: the Daily challenge page's hand after a match left: the same 64×32 hand quad, by the same rows, as before it.

use super::super::controls::Bindings;
use super::super::{Dev, Tex};
use super::*;

/// The Daily page open on today's runs, player 1 on the keyboard.
fn page() -> Menu {
    let net = super::super::online::View { cfg: Some(crate::net::Online { name: "Robin".into(), ..Default::default() }), ..Default::default() }; // F85: a set name (a default one asks first)
    let mut m = Menu { screen: Screen::Online, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
    let _ = m.net.daily.today(&super::page::daily_day());
    m.net.daily.open = true;
    m.sel = m.net.daily.first_row();
    m
}

/// Every hand quad the page draws with row `sel` chosen: its source and its place.
fn hands(m: &mut Menu, sel: usize, text: &super::super::Text) -> Vec<([f32; 4], [f32; 4])> {
    m.sel = sel;
    super::super::drawn(m, text, &Bindings::default(), &[], 0, 0.0).out.iter().filter(|q| q.tex == Tex::Cursor).map(|q| (q.src, q.dst)).collect()
}

/// A Doubles daily's tier played and quit (leaving a match is a loss: the run is over): back on its page, each tier row
/// still has one hand quad, the whole 64×32 hand at 64×32 (the layout's size; `render` widens it to the hand image's
/// `cursor::PAD` box), where it was by that row before the match. Only the layout: the hand's 3D image isn't drawn here.
#[test]
fn daily_hand_keeps_its_shape_after_a_match() {
    let text = super::super::pointer::tests::text_with_mods(0);
    let mut m = page();
    let k = |f: fn(&mut Press)| {
        let mut p = Press::default();
        f(&mut p);
        p
    };
    m.step(Dev::Keys, k(|p| p.page = true));
    assert_eq!(m.net.daily.kind(), Kind::Doubles);
    let before: Vec<_> = (0..TIERS).map(|t| hands(&mut m, t, &text)).collect();
    m.sel = m.net.daily.first_row();
    m.step(Dev::Keys, k(|p| p.ok = true));
    m.put(0, Some(Who::Disc(1)));
    m.step(Dev::Keys, k(|p| p.ok = true));
    m.put(1, Some(Who::Disc(5)));
    assert!(m.step(Dev::Keys, k(|p| p.ok = true)).contains(&Effect::Launch));
    // quit from the pause menu: the match left unfinished; the menu comes back on Main and `daily_record` reopens the page
    m.screen = Screen::Main;
    m.daily_record(None);
    assert!(m.net.daily.open && m.net.daily.shown().is_some_and(|r| r.over));
    for (t, was) in before.iter().enumerate() {
        let now = hands(&mut m, t, &text);
        assert_eq!(now.len(), 1, "tier {t}: {now:?}");
        let (src, dst) = now[0];
        assert_eq!(src, [0.0, 0.0, 64.0, 32.0], "tier {t}");
        assert_eq!([dst[2], dst[3]], [64.0, 32.0], "tier {t}");
        assert_eq!(&now, was, "tier {t}: the hand moved");
    }
}

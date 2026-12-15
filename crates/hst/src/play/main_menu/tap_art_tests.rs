//! B1149: a phone worked by taps draws no button art on the screens after the select either, when the on-screen pad
//! has taken 1P's seat (B752): the Ready-to-play confirm (its Rules and handicap keys), the name typer and the doubles
//! Swap teams pill. A real controller keeps its art there.

use super::super::pointer::tests::text_with_mods;
use super::super::{Bindings, Dev, Menu, Screen, Tex, drawn, title_bar};
use bevy::prelude::{Entity, default};

/// The on-screen pad's gamepad.
fn touch_pad() -> Entity {
    Entity::from_raw_u32(40).unwrap()
}

/// The button art drawn with `pad` connected, the on-screen pad (`touch`) or a real controller.
fn art(m: &Menu, touch: bool) -> usize {
    let mut m = m.clone();
    m.set_touch_pad(touch.then(touch_pad));
    let t = text_with_mods(m.mods.len());
    let out = super::super::look::with_touch(true, || drawn(&m, &t, &Bindings::default(), &[touch_pad()], 1, 0.0)).out;
    out.iter().filter(|q| matches!(q.tex, Tex::Glyph(..))).count()
}

/// The screens, 1P the pad's seat.
fn screens() -> Vec<(&'static str, Menu)> {
    let pad = Dev::Pad(touch_pad());
    let base = Menu { p1: Some(pad), seats: [Some(pad), None, None, None], ..default() };
    let mut confirm = Menu { screen: Screen::Confirm, ..base.clone() };
    confirm.bots[1] = true;
    confirm.players.iter_mut().take(2).for_each(|p| p.ready = true);
    let mut typer = Menu { screen: Screen::Chars, ..base.clone() };
    typer.names.open[0] = Some(super::super::names::Picker::Typing("AB".into(), 0));
    let mut list = Menu { screen: Screen::Chars, ..base.clone() };
    list.names.saved = vec!["Bo".into()];
    list.names.open[0] = Some(super::super::names::Picker::List(0));
    // doubles: the pad on 2P's seat may swap teams (1P the keyboard's, which draws no keys on a touch screen); a wide
    // window, where the cards are wide enough for the pill's key
    let swap = Menu { screen: Screen::Chars, doubles: true, grid: super::super::Grid::fit(16.0 / 9.0), p1: Some(Dev::Keys), seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    vec![("Ready to play", confirm), ("name typer", typer), ("name list", list), ("Swap teams", swap)]
}

#[test]
fn a_phone_worked_by_taps_draws_no_keys_for_the_on_screen_pads_seat() {
    title_bar::with_taps(true, || {
        let counts: Vec<_> = screens().iter().map(|(at, m)| (*at, art(m, true), art(m, false))).collect();
        // the on-screen pad's seat draws none; a controller's seat keeps its keys
        assert!(counts.iter().all(|&(_, touch, pad)| touch == 0 && pad > 0), "(screen, on-screen pad's art, a controller's): {counts:?}");
    });
}

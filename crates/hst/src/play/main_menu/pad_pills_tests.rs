//! B1008: a pointer test per screen: each press only a pad button reached has a pill or tap area drawn where the
//! pointer finds it, and a tap on it does what the button does.

use super::super::pointer::tests::{act_at, hits};
use super::super::pointer::{self, Act};
use super::super::{Dev, Effect, Menu, Press, Screen, default};

/// The drawn hit whose act is `act`: its middle finds it (nothing drawn over it), and a tap there is what pressing its
/// button does (`k` the press that button sends), which does something on this screen.
fn tap(m: &mut Menu, act: Act, k: Press) -> Vec<Effect> {
    let h = hits(m).0.into_iter().rev().find(|h| h.act == act).unwrap_or_else(|| panic!("no tap target for {act:?} on {:?}", m.screen));
    let [x, y, w, hh] = h.rect;
    assert_eq!(act_at(m, x + w / 2.0, y + hh / 2.0), Some(act), "{act:?} is covered");
    let (mut idle, mut pressed) = (m.clone(), m.clone());
    // a card's tap area focuses it first
    if let Act::Row(i, _) = act {
        (idle.sel, pressed.sel) = (i, i);
    }
    idle.step(Dev::Keys, Press::default());
    let by_button = pressed.step(Dev::Keys, k);
    let fx = m.point(Dev::Keys, act, true);
    assert_eq!(format!("{m:?}"), format!("{pressed:?}"), "the tap on {act:?} isn't its button");
    // (a card's tap area: its focus's sound first)
    assert!(fx.ends_with(&by_button), "{fx:?} vs the button's {by_button:?}");
    assert!(format!("{m:?}") != format!("{idle:?}") || fx.iter().any(|e| *e != Effect::Sound(1)), "{act:?} did nothing");
    fx
}

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut k = Press::default();
    f(&mut k);
    k
}

fn button(f: impl FnOnce(&mut Press) + Copy) -> (Act, Press) {
    (pointer::press(f), press(f))
}

/// Controllers: Add COM on an open seat's card, and Start.
#[test]
fn controllers_add_com_and_start() {
    let mut m = Menu { screen: Screen::Assign, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..default() };
    let card = press(|k| k.card = true);
    tap(&mut m, Act::Row(2, card), card);
    assert!(m.bots[2], "3P a computer player");
    let (start, k) = button(|k| k.name = true);
    tap(&mut m, start, k);
    assert_eq!(m.screen, Screen::Chars);
}

/// The character select: the favorite star on the tile under the cursor.
#[test]
fn character_tile_favorite() {
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.players[0].cursor = 6;
    let (fav, k) = button(|k| k.card = true);
    let fx = tap(&mut m, fav, k);
    assert!(fx.contains(&Effect::SaveFavorites), "{fx:?}");
    assert!(m.favorite(m.who(0)));
}

/// Gauntlet's ladder: Characters (Select), Singles / Doubles (□), Open to online (△).
#[test]
fn gauntlet_page_select_card() {
    let mut m = Menu { screen: Screen::Gauntlet, seats: [Some(Dev::Keys), None, None, None], ..default() };
    super::super::gauntlet::sample(&mut m, "gauntlet-ladder");
    for f in [|k: &mut Press| k.hand = true, |k: &mut Press| k.page = true, |k: &mut Press| k.card = true] {
        let mut m = m.clone();
        let (act, k) = button(f);
        tap(&mut m, act, k);
    }
}

/// Challenge's match list: Open to online (△) and Friends here (□).
#[test]
fn challenge_list_card_page() {
    let mut m = Menu { screen: Screen::Main, seats: [Some(Dev::Keys), None, None, None], ..default() };
    super::super::contest::challenge_sample(&mut m, false);
    (m.screen, m.challenge.page) = (Screen::Challenge, super::super::challenge_screen::Page::List);
    let words: Vec<&str> = m.challenge_legend().iter().map(|e| e.1).collect();
    for f in [|k: &mut Press| k.card = true, |k: &mut Press| k.page = true] {
        let mut m = m.clone();
        let (act, k) = button(f);
        if !k.page || m.challenge_friends_word().is_some() {
            tap(&mut m, act, k);
        }
    }
    assert!(!words.is_empty());
}

/// The tournament's standings: Not here? (△) and Standings (□).
#[test]
fn tournament_standings_card_page() {
    let mut m = Menu { screen: Screen::Tournament, seats: [Some(Dev::Keys), None, None, None], ..default() };
    super::super::tour::sample(&mut m, "tour-standings");
    for f in [|k: &mut Press| k.card = true, |k: &mut Press| k.page = true] {
        let mut m = m.clone();
        let (act, k) = button(f);
        tap(&mut m, act, k);
    }
}

/// Continue: Delete (△) on the chosen save asks to delete it.
#[test]
fn continue_delete() {
    let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], ..default() };
    super::super::continue_screen::sample(&mut m, "continue-screen");
    assert!(m.saved.open);
    let (act, k) = button(|k| k.card = true);
    tap(&mut m, act, k);
    assert!(m.saved.ask.is_some(), "the delete confirm");
}

/// The umpire picker: Hear voice (△).
#[test]
fn umpire_picker_hear_voice() {
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], ..default() };
    for p in &mut m.players {
        p.ready = true;
    }
    (m.sel, m.court, m.umpire, m.picking) = (4, 8, 2, Some(2));
    let (act, k) = button(|k| k.card = true);
    let fx = tap(&mut m, act, k);
    assert!(!fx.is_empty(), "the voice plays");
}

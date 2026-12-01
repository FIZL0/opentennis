//! Menu tests: devices.
use super::*;

#[test]
fn a_dropped_device_frees_its_seat() {
    let [pa, pb] = [5, 6].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    let ok = press(|p| &mut p.ok);
    let mut m = Menu { screen: Screen::Assign, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.step(pa, ok);
    m.step(pb, ok);
    assert_eq!(m.seats, [Some(Dev::Keys), Some(pa), Some(pb), None]);
    // B238: the ✕ on 2P (tapped, played as 1P's device): its seat is free, another device joins it
    m.point(Dev::Keys, pointer::Act::Drop(1), true);
    assert_eq!(m.seats, [Some(Dev::Keys), None, Some(pb), None]);
    m.step(pa, ok);
    assert_eq!(m.seats[1], Some(pa));
    // on the local roster (B331): back to the computer, the next device's ✕ takes it
    m.step(Dev::Keys, press(|p| &mut p.name));
    assert_eq!(m.screen, Screen::Chars);
    m.step(pb, ok);
    assert!(m.players[2].ready);
    m.step(pb, press(|p| &mut p.back)); // ready → picking again
    m.step(pb, press(|p| &mut p.back)); // ○ off its seat
    // down to two devices the roster stays doubles: pb's seat goes back to the computer
    assert_eq!((m.doubles, m.seats), (true, [Some(Dev::Keys), Some(pa), None, None]));
    assert!(!m.players[2].ready);
    assert_eq!(m.driven(pb), None);
    m.step(pb, ok); // back into the free seat
    assert_eq!((m.doubles, m.seats), (true, [Some(Dev::Keys), Some(pa), Some(pb), None]));
    m.point(Dev::Keys, pointer::Act::Drop(1), true);
    assert_eq!((m.doubles, m.seats), (true, [Some(Dev::Keys), None, Some(pb), None]));
    m.step(pb, ok); // seated already: readies its own, doesn't take a seat
    assert!(m.players[2].ready);
    // concept: 1P's ○ empties its seat, the others keep theirs
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert_eq!((m.screen, m.seats), (Screen::Chars, [Some(Dev::Open), None, Some(pb), None]));
}

/// The keyboard (and the mouse, its pointer) takes 1P over from a pad, and the free seat 1P's focus or the mouse
/// is on, not only the first free one; a driver that gave up its seat takes a free one back.
#[test]
fn the_keyboard_takes_1p_or_the_focused_free_seat() {
    let [pa, pb] = [5, 6].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    let ok = press(|p| &mut p.ok);
    let mut m = Menu { screen: Screen::Assign, doubles: true, seats: [Some(pa), Some(pb), None, None], ..default() };
    m.step(Dev::Keys, ok); // focus on 1P: the keyboard takes it, the pad goes to the first free seat
    assert_eq!(m.seats, [Some(Dev::Keys), Some(pb), Some(pa), None]);
    assert_eq!(m.lead(), Some(Dev::Keys));
    // pb taken off 2P
    m.sel = 1;
    m.step(Dev::Keys, press(|p| &mut p.page));
    assert_eq!(m.seats, [Some(Dev::Keys), None, Some(pa), None]);
    // a pad drives again: the mouse hovers 4P and clicks, the keyboard sits there (not on the first free, 2P)
    let mut m = Menu { screen: Screen::Assign, doubles: true, seats: [Some(pa), None, Some(pb), None], ..default() };
    m.point(pa, pointer::Act::Row(3, Press::default()), true);
    assert_eq!(m.seats, [Some(pa), None, Some(pb), Some(Dev::Keys)]);
    // 1P's focus on 2P, the keyboard's Enter moves it there
    m.sel = 1;
    m.step(Dev::Keys, ok);
    assert_eq!(m.seats, [Some(pa), Some(Dev::Keys), Some(pb), None]);
    // the driver moved itself off and was taken off: its ✕ on a free seat sits it back down
    let mut m = Menu { screen: Screen::Assign, doubles: true, seats: [Some(Dev::Keys), Some(pa), None, None], ..default() };
    m.step(Dev::Keys, ok); // pick up
    m.step(Dev::Keys, press(|p| &mut p.right)); // carry to 2P (pa up to 1P), the keyboard still drives
    m.step(Dev::Keys, ok); // put down
    m.step(Dev::Keys, press(|p| &mut p.page)); // take itself off 2P
    assert_eq!((m.seats, m.lead()), ([Some(pa), None, None, None], Some(Dev::Keys)));
    m.sel = 2;
    m.step(Dev::Keys, ok);
    assert_eq!(m.seats, [Some(pa), None, Some(Dev::Keys), None]);
}

#[test]
fn dropping_1p_moves_the_next_device_up() {
    let pa = Dev::Pad(Entity::from_raw_u32(5).unwrap());
    let mut m = Menu { screen: Screen::Assign, seats: [Some(Dev::Keys), None, None, None], ..default() };
    // alone too: 1P's seat waits for another controller, the keyboard still driving; the pad's ✕ takes it over
    assert!(m.point(Dev::Keys, pointer::Act::Drop(0), true).contains(&Effect::Sound(1)));
    assert_eq!((m.seats[0], m.lead()), (None, Some(Dev::Keys)));
    m.step(pa, press(|p| &mut p.ok));
    assert_eq!((m.seats, m.lead(), m.p1), ([Some(pa), None, None, None], Some(pa), Some(pa)));
    m.sel = 1;
    m.step(Dev::Keys, press(|p| &mut p.ok)); // the keyboard rejoins as 2P (1P's focus on it)
    m.sel = 0;
    assert_eq!(m.seats[..2], [Some(pa), Some(Dev::Keys)]);
    // 1P (now the pad) focuses 2P and swaps it back up; B437: the pad drives on, its move pending
    m.step(pa, press(|p| &mut p.right));
    m.step(pa, press(|p| &mut p.ok));
    m.step(pa, press(|p| &mut p.left));
    assert_eq!((&m.seats[..2], m.sel, m.lead(), m.lead_pending()), (&[Some(Dev::Keys), Some(pa)][..], 0, Some(pa), Some(Some(1))));
    // user 2026-10-21: the keyboard, moved onto 1P, takes the screen at its first press; its Start leaves
    m.step(Dev::Keys, press(|p| &mut p.down));
    assert_eq!((m.lead(), m.lead_pending()), (Some(Dev::Keys), None));
    m.step(Dev::Keys, press(|p| &mut p.name));
    assert_eq!((m.screen, m.lead()), (Screen::Chars, Some(Dev::Keys)));
    assert!(m.droppable(0)); // concept: the select's 1P may leave its seat
}

#[test]
fn an_unseated_keyboard_backs_out_of_the_local_roster() {
    // the pads seated may be unplugged: the keyboard's Esc still leaves
    let pa = Dev::Pad(Entity::from_raw_u32(5).unwrap());
    let mut m = Menu { screen: Screen::Chars, seats: [Some(pa), None, None, None], ..default() };
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert_eq!((m.screen, m.seats), (Screen::Main, [None; 4]));
}

#[test]
fn keyboard_p1_ignores_other_pads_in_the_menus() {
    let pad = Dev::Pad(Entity::from_raw_u32(3).unwrap());
    let mut m = Menu { screen: Screen::Press, ..default() };
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.screen = Screen::Main;
    // the pad neither moves the main menu nor picks its row
    m.step(pad, press(|p| &mut p.down));
    assert_eq!(m.sel, 0);
    m.step(pad, press(|p| &mut p.ok));
    assert_eq!(m.screen, Screen::Main);
    // the keyboard starts Local as 1P; on the select the pad still joins as 2P
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.step(Dev::Keys, press(|p| &mut p.ok)); // F8: Singles on Local's mode list
    assert_eq!((m.screen, m.seats[0]), (Screen::Chars, Some(Dev::Keys)));
    m.step(pad, press(|p| &mut p.ok));
    assert_eq!(m.seats[..2], [Some(Dev::Keys), Some(pad)]);
}

#[test]
fn four_humans_any_device_any_seat() {
    let [p0, p1, p2] = [3, 9, 11].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    let ok = press(|p| &mut p.ok);
    let mut m = Menu::default();
    m.step(p1, ok); // a pad chose Local: it is 1P, on the roster (B331)
    m.step(p1, ok); // F8: Singles on Local's mode list
    assert_eq!(m.screen, Screen::Chars);
    // each device's ✕ joins the next free seat; B361: the third makes it doubles, 2P staying 1P's partner
    m.step(p2, ok);
    assert_eq!((m.doubles, m.seats), (false, [Some(p1), Some(p2), None, None]));
    m.step(p0, ok);
    assert_eq!((m.doubles, m.seats), (true, [Some(p1), Some(p2), Some(p0), None]));
    m.step(Dev::Keys, ok);
    assert_eq!(m.seats, [Some(p1), Some(p2), Some(p0), Some(Dev::Keys)]);
    // every seat is a human: each readies its own player, 1P never drives another
    for (i, d) in [p1, p2, p0, Dev::Keys].into_iter().enumerate() {
        assert_eq!(m.driven(d), Some(i));
        m.step(d, press(|p| &mut p.next));
        for _ in 0..i {
            m.step(d, press(|p| &mut p.right));
        }
        m.step(d, ok);
    }
    assert_eq!(m.screen, Screen::Confirm);
    let a = m.args(&[3, 9, 11].map(|n| Entity::from_raw_u32(n).unwrap()));
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    assert_eq!(flag("--pads"), "1,2,0,k");
    // the match reads them back
    let seats: Vec<_> = flag("--pads").split(',').map(Seat::parse).collect();
    assert_eq!(seats, [Some(Seat::Pad(1)), Some(Seat::Pad(2)), Some(Seat::Pad(0)), Some(Seat::Keys)]);
    // singles: the keyboard can be 2P
    let mut m = Menu::default();
    m.step(p0, ok);
    m.step(p0, ok); // F8: Singles on Local's mode list
    m.step(Dev::Keys, ok);
    assert_eq!((m.doubles, m.seats), (false, [Some(p0), Some(Dev::Keys), None, None]));
    assert_eq!(m.args(&[]).iter().skip_while(|x| *x != "--pads").nth(1).unwrap(), "-,k");
}

/// F31: on the local Ready to play? screen 1P picks up 3P's card in doubles and drops it on 2P's slot: the two swap,
/// picks and controllers with them; ○ puts a carried card back; 1P's slot never goes to a computer player; ✕ on
/// the card's own slot picks it again, as before.
#[test]
fn p1_carries_a_player_card_to_another_slot() {
    let [pa, pb] = [5, 6].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    let key = |f: fn(&mut Press) -> &mut bool| press(f);
    let mut m = Menu { screen: Screen::Confirm, doubles: true, seats: [Some(pa), None, Some(pb), None], bots: [false, true, false, false], ..default() };
    for (p, pl) in m.players.iter_mut().enumerate() {
        (pl.cursor, pl.ready) = (p * 3 + 1, true);
    }
    let picks = m.players;
    m.sel = CONFIRM_ROWS + 2;
    // another person can't pick it up; 1P can
    m.step(pb, key(|p| &mut p.ok));
    assert_eq!(m.carry, None);
    m.step(pa, key(|p| &mut p.ok));
    assert_eq!(m.carry, Some(2));
    // carried over 2P's slot and dropped: they trade places
    m.step(pa, key(|p| &mut p.left));
    assert_eq!(m.carry_over(), Some(1));
    m.step(pa, key(|p| &mut p.ok));
    assert_eq!(m.carry, None);
    assert_eq!(m.seats, [Some(pa), Some(pb), None, None]);
    assert_eq!(m.bots, [false, false, true, false]);
    assert_eq!([m.players[1], m.players[2]], [picks[2], picks[1]]);
    assert_eq!((m.screen, m.driven(pb)), (Screen::Confirm, Some(1)));
    // ○ puts it back where it was
    m.step(pa, key(|p| &mut p.ok));
    m.step(pa, key(|p| &mut p.right));
    m.step(pa, key(|p| &mut p.back));
    assert_eq!((m.carry, m.sel, m.seats), (None, CONFIRM_ROWS + 1, [Some(pa), Some(pb), None, None]));
    // the computer player can't go to 1P's slot (no controller left there)
    assert!(!m.card_swaps(2, 0) && m.card_swaps(2, 3) && m.card_swaps(0, 1));
    // two humans: 1P carries its own card onto 2P's slot; the pads trade slots and the one now on 1P drives
    m.sel = CONFIRM_ROWS;
    m.step(pa, key(|p| &mut p.ok));
    m.step(pa, key(|p| &mut p.right));
    m.step(pa, key(|p| &mut p.ok));
    assert_eq!((m.seats, m.lead(), m.driven(pa)), ([Some(pb), Some(pa), None, None], Some(pb), Some(1)));
    let pa = pb;
    // ✕ ✕ on its own slot: that card picked again
    m.sel = CONFIRM_ROWS + 3;
    m.step(pa, key(|p| &mut p.ok));
    m.step(pa, key(|p| &mut p.ok));
    assert_eq!((m.carry, m.screen, m.players[3].ready), (None, Screen::Chars, false));
}

/// F31: the carried card draws lifted over the slot it hovers at any aspect, within the menu's quad pool.
#[test]
fn a_carried_card_lifts_over_its_target() {
    let t = pointer::tests::text_with_mods(0);
    let bind = controls::Bindings::default();
    let mut m = Menu { screen: Screen::Confirm, doubles: true, seats: [Some(Dev::Keys), None, None, None], bots: [false, true, true, false], ..default() };
    for (p, pl) in m.players.iter_mut().enumerate() {
        (pl.cursor, pl.ready) = (p * 3 + 1, true);
    }
    for a in [21.0 / 9.0, 16.0 / 9.0, 1.6, 4.0 / 3.0, 9.0 / 16.0] {
        m.grid = Grid::fit(a);
        (m.carry, m.sel) = (None, CONFIRM_ROWS + 1);
        let still = drawn(&m, &t, &bind, &[], 0, 0.0).out;
        m.carry = Some(2);
        let held = drawn(&m, &t, &bind, &[], 0, 0.0).out;
        assert!(held.len() > still.len() && held.len() < POOL, "{a}: {} quads", held.len());
        let legend = legend::acts(&m, Dev::Keys);
        assert!(legend.iter().any(|(_, w)| w == "Swap") && legend.iter().any(|(_, w)| w == "Cancel"), "{a}: {legend:?}");
    }
}

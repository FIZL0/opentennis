//! Menu tests: F33, 1P removing another player from the local select / Ready to play? with □.
use super::*;

/// Local doubles Ready to play?: 1P (`pa`), 2P a computer player, 3P (`pc`), 4P a computer player, all ready.
fn ready(pa: Dev, pc: Dev) -> Menu {
    let mut m = Menu { screen: Screen::Confirm, doubles: true, seats: [Some(pa), None, Some(pc), None], bots: [false, true, false, true], ..default() };
    m.grid = Grid::fit(16.0 / 9.0);
    for (p, pl) in m.players.iter_mut().enumerate() {
        (pl.cursor, pl.random, pl.ready) = (p * 3 + 1, false, true);
    }
    m
}

/// 1P's □ on 3P's plate takes 3P off: the slot empties (back to the computer, unpicked), 3P's pad is free and its ✕
/// joins again; the legend says □ Remove on the plate, and 1P's own plate can't be removed.
#[test]
fn p1_removes_3p_and_a_com() {
    let [pa, pc] = [5, 7].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    let mut m = ready(pa, pc);
    let page = press(|p| &mut p.page);
    // 1P's own plate: nothing to remove
    m.sel = CONFIRM_ROWS;
    assert!(!legend::acts(&m, pa).iter().any(|(_, l)| l == "Remove"));
    m.step(pa, page);
    assert_eq!((m.seats[0], m.screen), (Some(pa), Screen::Confirm));
    // 3P can't remove anyone: 1P's presses only
    m.sel = CONFIRM_ROWS + 2;
    assert!(m.remove_target(pc).is_none());
    assert!(legend::acts(&m, pa).iter().any(|(a, l)| *a == legend::Act::Page && l == "Remove"));
    let fx = m.step(pa, page);
    assert!(fx.contains(&Sound(LEAVE_SOUND)), "{fx:?}");
    // B828a: an open slot now, filled at Start: Ready to play? stays
    assert_eq!((m.seats, m.players[2].ready, m.screen), ([Some(pa), None, None, None], false, Screen::Confirm));
    assert!(m.add_com_slot(2));
    // 3P's pad is free: its ✕ joins again
    m.step(pc, press(|p| &mut p.ok));
    assert!(m.seats.contains(&Some(pc)));

    // a computer player: removed, its slot open again (B828a: "Add CPU", filled at Start)
    let mut m = ready(pa, pc);
    m.sel = CONFIRM_ROWS + 3;
    m.step(pa, page);
    assert_eq!((m.seats, m.players[3].ready, m.screen), ([Some(pa), None, Some(pc), None], false, Screen::Confirm));
    assert!(m.add_com_slot(3) && !m.bots[3]);
    // B828a: ✕ on its open plate adds a computer player there again, its pick open for 1P on the select
    m.step(pa, press(|p| &mut p.ok));
    assert_eq!((m.screen, m.bots[3], m.driven(pa)), (Screen::Chars, true, Some(3)));
    // an unpicked computer has nothing to remove
    assert!(!m.card_removable(3));
}

/// The select (F31b): 1P up on 2P's card removes them with □; the keyboard's Tab and a tap on the card's Remove pill
/// do the same.
#[test]
fn removing_on_the_select_by_tab_and_tap() {
    let pb = Dev::Pad(Entity::from_raw_u32(6).unwrap());
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), Some(pb), None, None], ..default() };
    m.grid = Grid::fit(16.0 / 9.0);
    for (p, pl) in m.players.iter_mut().enumerate() {
        (pl.cursor, pl.random, pl.ready) = (p * 3 + 1, false, p == 3);
    }
    m.card_hover = Some(1);
    assert!(legend::acts(&m, Dev::Keys).iter().any(|(_, l)| l == "Remove"));
    m.step(Dev::Keys, press(|p| &mut p.page));
    assert_eq!(m.seats[1], None);
    // the ready computer on 4P: a tap on its pill
    m.card_hover = Some(3);
    let pill = pointer::tests::hits(&m).0.into_iter().find(|h| h.act == pointer::Act::Drop(3));
    assert!(pill.is_some(), "4P's card shows a Remove pill");
    m.point(Dev::Keys, pointer::Act::Drop(3), true);
    assert!(!m.players[3].ready);
    // 1P's own card shows none
    m.card_hover = Some(0);
    assert!(!pointer::tests::hits(&m).0.iter().any(|h| matches!(h.act, pointer::Act::Drop(_))));
}

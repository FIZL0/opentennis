//! B854: a doubles cup's select: the cards say 1P–4P, each team's name once over its pair (1P+2P the first side's
//! team, 3P+4P the other's), and in the match 1P and 2P are partners on one side.
use super::*;
use crate::play::tournament::Side;

/// The sample cup's next match (two teams of people) on its select.
fn select() -> Menu {
    let mut m = Menu::default();
    super::super::tour::sample(&mut m, "tour-doubles-pick");
    assert_eq!((m.screen, m.doubles), (Screen::Chars, true));
    m
}

/// The cards carry no team name (their header says 1P–4P); the two names are the match's sides', first side first,
/// and the cards sit lower to make room for them over the pairs.
#[test]
fn team_names_over_their_pairs() {
    let m = select();
    let c = m.tour.cup.as_ref().unwrap();
    let at = m.tour.pick.unwrap();
    let side = |s: usize| match c.side(at.0, at.1, s) {
        Side::In(e) => c.name(e),
        _ => unreachable!(),
    };
    assert_eq!(m.tour_team_names(), Some([side(0), side(1)]));
    for p in 0..4 {
        assert_eq!(m.tour_card_name(p), Some(None), "seat {p}: no name on the card");
        let name = m.player_name(p);
        assert!(name.as_deref() != Some(side(0).as_str()) && name.as_deref() != Some(side(1).as_str()), "seat {p}: {name:?}");
    }
    let mut single = m.clone();
    single.doubles = false;
    assert_eq!(single.tour_team_names(), None);
    let lower = m.columns().parts(0).card[1] - single.columns().parts(0).card[1];
    assert!((lower - super::super::roster::teams::TEAM_LINE * super::super::roster::PY).abs() < 1e-3, "{lower}");
}

/// Four people seated 1P–4P: the match gets 1P's and 2P's characters as players 1 and 3 (one side's two; the match's
/// pad slots map slot 1 → player 3), 3P's and 4P's as players 2 and 4, each seat's controller in its own slot.
#[test]
fn first_pair_partners_in_the_match() {
    let mut m = select();
    let pads = [1, 2, 3].map(|k| Entity::from_raw_u32(k).unwrap());
    m.seats = [Some(Dev::Keys), Some(Dev::Pad(pads[0])), Some(Dev::Pad(pads[1])), Some(Dev::Pad(pads[2]))];
    m.bots = [false; 4];
    for p in 0..4 {
        m.players[p] = Player { cursor: 1 + p, costume: 0, ready: true, ..Player::default() };
    }
    let chars: Vec<usize> = (0..4).map(|p| m.players[p].char()).collect();
    m.step(Dev::Keys, press(|p| &mut p.down));
    assert_eq!(m.screen, Screen::Confirm);
    m.sel = 0;
    let out = m.step(Dev::Keys, pointer::OK);
    assert!(out.contains(&Effect::Launch), "{out:?}");
    let a = m.tour_flags(m.args(&pads));
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    let match_chars: Vec<usize> = flag("--chars").split(',').map(|s| s.parse().unwrap()).collect();
    assert_eq!(match_chars, [chars[0], chars[2], chars[1], chars[3]], "1P and 2P are match players 1 and 3, one side");
    assert_eq!(flag("--pads"), "k,0,1,2", "each seat's controller in its own slot");
    let [n0, n1] = m.tour.cup.as_ref().map(|c| c.sides(m.tour.playing.unwrap().0, m.tour.playing.unwrap().1)).map(|s| s.map(|x| match x {
        Side::In(e) => m.tour.cup.as_ref().unwrap().name(e),
        _ => String::new(),
    })).unwrap();
    assert_eq!(flag("--names"), format!("{n0},{n1},{n0},{n1}"), "each team's name over both its people");
}

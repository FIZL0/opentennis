//! B832c: a run's characters are picked once: Play on the Ladder launches the next match on them, every rung, with no
//! second trip to the character select; Select on the Ladder opens it to change them.

use super::tests::ranks;
use super::*;

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut p = Press::default();
    f(&mut p);
    p
}

/// Setup's Play, a character readied: the Ladder. Its Play launches the match on that pick (costume and hand too)
/// without the character select; after a win, Play again goes straight to the next rung's match.
#[test]
fn ladder_play_launches_on_the_picks_without_the_roster() {
    set_ranks(&ranks());
    let ok = press(|p| p.ok = true);
    let mut m = Menu::default();
    m.gauntlet_open(&mut Vec::new());
    assert_eq!(m.gauntlet.page, Page::Setup);
    m.gauntlet.you = Some(Who::Disc(2));
    m.step(Dev::Keys, press(|p| p.name = true)); // Play: the character select
    assert_eq!(m.screen, Screen::Chars);
    (m.gauntlet.costume, m.gauntlet.swap) = (1, true);
    m.players[0].cursor = super::super::GRID.iter().position(|g| g.0 == 2).unwrap();
    (m.players[0].costume, m.players[0].swap) = (1, true);
    m.step(Dev::Keys, ok); // readied: the run begins
    assert_eq!((m.screen, m.gauntlet.page, m.sel), (Screen::Gauntlet, Page::Ladder, 0));
    let r = m.gauntlet.run.clone().expect("a run");
    assert_eq!(r.you, (Char::Disc(2), 1));
    for rung in 0..2 {
        let out = m.step(Dev::Keys, ok); // Play
        assert!(out.contains(&Effect::Launch), "rung {rung}: {out:?}");
        assert_ne!(m.screen, Screen::Chars, "rung {rung}");
        assert_eq!(m.screen, Screen::Playing, "rung {rung}");
        let r = m.gauntlet.run.clone().unwrap();
        assert_eq!((m.players[0].char(), m.players[0].costume, m.players[0].swap), (2, 1, true), "rung {rung}");
        assert_eq!(Some(m.players[1].char()), r.foe.0.disc(), "rung {rung}");
        // back from the match, won: the Ladder a rung up, Play focused
        m.gauntlet.playing = false;
        m.gauntlet_back(None, Some((0, [4, 1])), &mut Vec::new());
        assert_eq!((m.screen, m.gauntlet.page, m.sel, m.gauntlet.run.as_ref().map(|r| r.wins())), (Screen::Gauntlet, Page::Ladder, 0, Some(rung + 1)));
    }
}

/// Select on the Ladder opens the character select on the run's pick, the computer player locked; ○ there goes back
/// to the Ladder with the run's picks as they were. The legend says so.
#[test]
fn select_on_the_ladder_changes_characters() {
    set_ranks(&ranks());
    let l = ladder(&ranks());
    let mut m = Menu::default();
    m.gauntlet.run = Some(Run::new(&l, 3, Some(Char::Disc(0)), 4, 7));
    m.gauntlet_open(&mut Vec::new());
    assert_eq!(m.gauntlet.page, Page::Ladder);
    assert!(m.gauntlet_legend().iter().any(|&(a, w)| a == super::super::legend::Act::Hand && w == "Characters"));
    let foe = m.gauntlet.run.as_ref().unwrap().foe.0.disc().unwrap();
    m.step(Dev::Keys, press(|p| p.hand = true));
    assert_eq!((m.screen, m.players[0].char(), m.players[1].char(), m.players[1].ready), (Screen::Chars, 0, foe, true));
    m.step(Dev::Keys, press(|p| p.back = true));
    assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Ladder));
    assert_eq!(m.gauntlet.run.as_ref().unwrap().you, (Char::Disc(0), 0));
}

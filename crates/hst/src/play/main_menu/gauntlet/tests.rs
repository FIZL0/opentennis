use super::*;

/// Ranks by row as on the disc's AI table, for a small made-up ladder: each character's costumes 0–3 at rank
/// `ch`, 5–8 at `ch + 1`, 4 and 9 at `ch + 2`; in doubles characters 0–3 at rank 0, 4–7 at 1, 8–11 at 2, 12–13 at 3.
/// One table for every Gauntlet test: they share the menu's ranks.
pub(super) fn ranks() -> Vec<u8> {
    let mut v = vec![0u8; 14 * 10];
    for ch in 0..14 {
        v[ch] = ch as u8;
        v[14 + ch] = ch as u8 + 1;
        v[42 + ch] = ch as u8 + 2;
        // F37: doubles, four characters to a rank (the last two)
        for row in [84, 98, 126] {
            v[row + ch] = (ch / 4) as u8;
        }
    }
    v
}

/// A disc character's pick.
fn d(ch: usize, k: usize) -> (Char, usize) {
    (Char::Disc(ch), k)
}

const ASHLEY: Option<Char> = Some(Char::Disc(0));

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut p = Press::default();
    f(&mut p);
    p
}

#[test]
fn the_ladder_has_a_rung_per_rank_lowest_first() {
    let l = ladder(&ranks());
    assert_eq!(l.iter().map(|r| r.rank).collect::<Vec<_>>(), (0..16).collect::<Vec<u8>>());
    assert_eq!(l[0].picks, [d(0, 0), d(0, 1), d(0, 2), d(0, 3)]);
    assert!(l[15].picks.iter().all(|p| p.0 == Char::Disc(13) && (p.1 == 4 || p.1 == 9)));
}

#[test]
fn each_win_is_a_rank_up_and_the_top_stays_the_top() {
    let l = ladder(&ranks());
    let mut r = Run::new(&l, 13, ASHLEY, 4, 3);
    assert_eq!((r.start, r.rank, r.you.clone()), (13, 13, d(0, 0)));
    assert!(l[13].picks.contains(&r.foe) && r.foe.0 != Char::Disc(0));
    r.won(&l, [4, 1]);
    assert_eq!((r.rank, r.wins()), (14, 1));
    assert!(l[14].picks.contains(&r.foe));
    r.won(&l, [4, 2]);
    r.won(&l, [5, 3]);
    assert_eq!((r.rank, r.wins()), (15, 3), "past the top: the top again");
    assert_eq!(r.beaten.iter().map(|b| b.rank).collect::<Vec<_>>(), [13, 14, 15]);
}

#[test]
fn your_character_on_the_same_costume_changes_costume() {
    let l = ladder(&ranks());
    // rank 0 is only character 0's: you on character 0 meet yourself
    let mut r = Run::new(&l, 0, ASHLEY, 4, 9);
    assert_eq!(r.foe.0, Char::Disc(0));
    r.foe = d(0, 0);
    assert_eq!(r.match_picks(), [d(0, 1), d(0, 0)]);
    r.foe = d(0, 2);
    assert_eq!(r.match_picks(), [d(0, 0), d(0, 2)]);
}

#[test]
fn best_is_most_wins_then_highest_rank() {
    let b = |wins, top| Best { wins, start: 0, top };
    assert!(b(3, 2).beats(None));
    assert!(b(3, 2).beats(Some(&b(2, 9))));
    assert!(b(3, 4).beats(Some(&b(3, 2))));
    assert!(!b(3, 2).beats(Some(&b(3, 2))));
}

#[test]
fn team_run_draws_a_pair() {
    // F34: a team-up run's rung is two computer players of the same rank, two characters where the rung has them;
    // the first is drawn as a solo run's
    let l = vec![Rung { rank: 0, picks: vec![d(0, 0), d(1, 0), d(2, 1)] }, Rung { rank: 3, picks: vec![d(4, 2), d(5, 0), d(6, 3)] }];
    for seed in 0..20 {
        let solo = Run::new(&l, 1, Some(Char::Disc(4)), 4, seed);
        let mut r = Run::team(&l, 1, (4, 2), 4, seed);
        assert_eq!((r.foe.clone(), r.you.clone()), (solo.foe, d(4, 2)));
        let pair = r.pair.clone().unwrap();
        assert!(pair.0 != r.foe.0 && pair.0 != Char::Disc(4) && l[1].picks.contains(&pair), "{seed}: {r:?}");
        r.won(&l, [4, 1]);
        assert!(r.pair.as_ref().is_some_and(|p| p.0 != r.foe.0));
    }
}

#[test]
fn saved_text_round_trips() {
    let l = ladder(&ranks());
    let mut r = Run::new(&l, 2, None, 6, 5);
    r.won(&l, [6, 4]);
    let s = Saved { run: Some(r), best: Some(Best { wins: 7, start: 1, top: 8 }), team: None, ..Default::default() };
    let back: Saved = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back, s);
}

/// The main menu's Gauntlet row to a run: the setup page, a start rank picked, a match launched against the start
/// rank's computer player; a win, a rank up; a loss, the Run over page with the best kept.
#[test]
fn main_menu_to_a_run_and_its_end() {
    set_ranks(&ranks());
    let ok = press(|p| p.ok = true);
    let mut m = Menu::default();
    m.sel = m.main_at(home::Row::Gauntlet);
    m.step(Dev::Keys, ok);
    assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Setup));
    m.step(Dev::Keys, press(|p| p.down = true)); // past Format (F37)
    m.step(Dev::Keys, press(|p| p.right = true)); // start one rank up
    m.step(Dev::Keys, press(|p| p.up = true));
    m.step(Dev::Keys, press(|p| p.up = true)); // wraps to Choose your player
    assert_eq!((m.gauntlet_setup_row(), m.gauntlet.doubles), (SetupRow::Go, false));
    // F22: the character select, the opponent a locked Random card; 1P on Ashley, ready: the run starts
    m.gauntlet.you = Some(Who::Disc(0));
    m.step(Dev::Keys, ok);
    assert_eq!((m.screen, m.players[0].char(), m.players[1].random && m.players[1].ready), (Screen::Chars, 0, true));
    let out = m.step(Dev::Keys, ok);
    assert!(out.contains(&Effect::GauntletSave));
    let r = m.gauntlet.run.clone().expect("a run");
    assert_eq!((r.start, r.you.0.disc(), r.games, m.gauntlet.page), (1, Some(0), 4, Page::Ladder));
    m.step(Dev::Keys, ok); // Play: the character select on the run's pick, the opponent locked on its own
    assert_eq!((m.screen, m.players[0].char(), m.players[1].char(), m.players[1].ready), (Screen::Chars, 0, r.foe.0.disc().unwrap(), true));
    let out = m.step(Dev::Keys, ok);
    assert!(out.contains(&Effect::Launch));
    assert_eq!((m.screen, m.doubles, m.seats[0], m.seats[1], m.games, m.sets), (Screen::Playing, false, Some(Dev::Keys), None, 4, 0));
    assert_eq!([Some(m.players[0].char()), Some(m.players[1].char())], [r.you.0.disc(), r.foe.0.disc()]);
    assert_eq!(m.players[1].costume, r.foe.1);
    // back from the match, won
    m.screen = Screen::Main;
    m.gauntlet.playing = false;
    let mut out = Vec::new();
    m.gauntlet_record(0, [4, 2], &mut out);
    let r = m.gauntlet.run.clone().expect("still on");
    assert_eq!((r.rank, r.wins(), m.gauntlet.page), (2, 1, Page::Ladder));
    // lost: run over, best kept
    m.gauntlet_record(1, [1, 4], &mut out);
    assert_eq!((m.gauntlet.page, m.gauntlet.run.is_none()), (Page::Over, true));
    let o = m.gauntlet.over.as_ref().unwrap();
    assert_eq!((o.lost, o.new_best, o.run.wins()), (Some([1, 4]), true, 1));
    assert_eq!(m.gauntlet.best, Some(Best { wins: 1, start: 1, top: 2 }));
    // Try again: the same start
    m.screen = Screen::Gauntlet;
    m.step(Dev::Keys, ok);
    assert_eq!((m.gauntlet.page, m.gauntlet.run.as_ref().map(|r| (r.start, r.wins()))), (Page::Ladder, Some((1, 0))));
    // Quit, Save and Quit keeps the run (B832a); Gauntlet opens on its Ladder again
    m.step(Dev::Keys, press(|p| p.back = true));
    m.step(Dev::Keys, ok);
    assert_eq!((m.screen, m.sel), (Screen::Main, m.main_at(home::Row::Gauntlet)));
    assert!(m.gauntlet.run.is_some());
    m.step(Dev::Keys, ok);
    assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Ladder));
}

/// A run kept from an earlier session: Try again repeats its start, character and length, not the Setup defaults;
/// a match left before its end ends the run as given up, the best reaching only the ranks played.
#[test]
fn a_resumed_run_tries_again_from_its_own_start_and_a_left_match_ends_it() {
    set_ranks(&ranks());
    let l = ladder(&ranks());
    let mut m = Menu::default();
    let mut r = Run::new(&l, 5, Some(Char::Disc(3)), 6, 2);
    r.won(&l, [6, 2]);
    m.gauntlet.run = Some(r);
    let mut out = Vec::new();
    m.gauntlet_open(&mut out);
    m.gauntlet_launch(&mut out);
    m.screen = Screen::Main;
    assert!(m.gauntlet_frame(&mut out));
    let o = m.gauntlet.over.as_ref().expect("left: over");
    assert_eq!((o.lost, m.gauntlet.best.map(|b| (b.wins, b.top))), (None, Some((1, 5))));
    m.step(Dev::Keys, press(|p| p.ok = true)); // Try again
    let r = m.gauntlet.run.as_ref().unwrap();
    assert_eq!((r.start, r.you.0.disc(), r.games, r.wins()), (5, Some(3), 6, 0));
}

/// F26: a rung won, Play opens the character select on the last pick; another character readied plays the next
/// match and is kept in the saved run; the computer player is drawn again when it was on that character.
#[test]
fn gauntlet_pick_changes_between_rungs() {
    set_ranks(&ranks());
    let l = ladder(&ranks());
    let ok = press(|p| p.ok = true);
    let mut m = Menu::default();
    let mut out = Vec::new();
    m.gauntlet.run = Some(Run::new(&l, 3, ASHLEY, 4, 7));
    m.gauntlet_open(&mut out);
    m.screen = Screen::Gauntlet;
    m.gauntlet_record(0, [4, 1], &mut out);
    let r = m.gauntlet.run.clone().unwrap();
    assert_eq!((r.wins(), r.you.0.disc()), (1, Some(0)));
    m.sel = 0;
    m.step(Dev::Keys, ok); // Play
    assert_eq!((m.screen, m.players[0].char(), m.players[0].ready), (Screen::Chars, 0, false));
    // onto the computer player's own character: it is drawn again on another
    let to = r.foe.0.disc().unwrap();
    m.players[0].cursor = super::super::GRID.iter().position(|g| g.0 == to).unwrap();
    m.players[0].costume = 2;
    let out = m.step(Dev::Keys, ok);
    assert!(out.contains(&Effect::GauntletSave) && out.contains(&Effect::Launch), "{out:?}");
    let r = m.gauntlet.run.clone().unwrap();
    assert_eq!((r.you.clone(), r.wins()), (d(to, 2), 1));
    assert_ne!(r.foe.0, Char::Disc(to));
    assert!(l[rung_of(&l, r.rank)].picks.contains(&r.foe));
    assert_eq!((m.screen, [m.players[0].char(), m.players[1].char()]), (Screen::Playing, [to, r.foe.0.disc().unwrap()]));
    assert_eq!(m.players[0].costume, 2);
    // the saved run keeps the latest pick
    let back: Saved = serde_json::from_str(&serde_json::to_string(&Saved { run: m.gauntlet.run.clone(), best: None, team: None, ..Default::default() }).unwrap()).unwrap();
    assert_eq!(back.run.unwrap().you, d(to, 2));
    // ○ on the pick goes back to the Ladder with the run as it was
    m.screen = Screen::Gauntlet;
    m.gauntlet.playing = false;
    m.sel = 0;
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, press(|p| p.back = true));
    assert_eq!((m.screen, m.gauntlet.page, m.gauntlet.run.as_ref().map(|r| r.you.clone())), (Screen::Gauntlet, Page::Ladder, Some(d(to, 2))));
}

#[test]
fn give_up_ends_the_run() {
    set_ranks(&ranks());
    let mut m = Menu::default();
    let mut out = Vec::new();
    m.gauntlet_open(&mut out);
    m.gauntlet_begin(&mut out);
    m.step(Dev::Keys, press(|p| p.right = true)); // Give up
    m.step(Dev::Keys, press(|p| p.ok = true));
    let o = m.gauntlet.over.as_ref().expect("over");
    assert_eq!((m.gauntlet.page, o.lost, m.gauntlet.run.is_none()), (Page::Over, None, true));
}

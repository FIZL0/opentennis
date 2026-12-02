//! F27: Open to online's tests.

use super::super::super::gauntlet::{self, Gauntlet};
use super::super::View;
use super::*;
use crate::net::{CPU, Online, Room, Seat};

const HOST: &str = "host";

fn ladder() -> Vec<Rung> {
    (0..5u8).map(|r| Rung { rank: r, picks: vec![(Char::Disc(r as usize * 2), 0), (Char::Disc(r as usize * 2 + 1), 5), (Char::Disc(13), r as usize % 4)] }).collect()
}

/// A lobby opened to online from `mode`'s page: the host (Ann, Carol-ish pick 3) and, with `buddy`, Bo on pick 5.
fn opened(mode: u8, hosting: bool, buddy: bool) -> Menu {
    let mut r = Room { doubles: true, team: mode, seats: vec![None; 4], ..Room::default() };
    r.names.insert(HOST.into(), "Ann".into());
    r.seats[0] = Some(Seat { peer: HOST.into(), pick: Pick::disc(3, 1) });
    if buddy {
        r.names.insert("g".into(), "Bo".into());
        r.seats[1] = Some(Seat { peer: "g".into(), pick: Pick::disc(5, 0) });
        r.ready.insert("g".into());
    }
    let me = if hosting { HOST } else { "g" };
    let team = Team { open: if hosting { mode } else { 0 }, own: hosting, ..Team::default() };
    let net = View { room: Some(r), hosting, me: me.into(), go: Some(Go::Host), team, ..View::default() };
    Menu { screen: Screen::Lobby, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() }
}

fn cmds(fx: &[Effect]) -> Vec<Cmd> {
    fx.iter().filter_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect()
}

fn singles_run() -> Run {
    Run::new(&ladder(), 1, Some(Char::Disc(3)), 4, 7)
}

/// △ on Gauntlet's Ladder and Setup and on Challenge's list asks to open to online; the lobby it hosts is already in
/// that team-up mode (doubles), its runs the host's own, and the online select comes up as for any lobby.
#[test]
fn triangle_hosts_a_team_up_lobby() {
    let card = Press { card: true, ..Press::default() };
    for page in [Page::Ladder, Page::Setup] {
        let mut m = Menu { screen: Screen::Gauntlet, gauntlet: Gauntlet { run: Some(singles_run()), page, ..Gauntlet::default() }, ..Menu::default() };
        let mut out = Vec::new();
        m.gauntlet_step(card, &mut out);
        assert!(out.contains(&Effect::Online(Fx::Open(TEAM_GAUNTLET))), "{page:?}: {out:?}");
    }
    let mut m = Menu { screen: Screen::Challenge, ..Menu::default() };
    let mut out = Vec::new();
    m.challenge_step(card, &mut out);
    assert!(out.contains(&Effect::Online(Fx::Open(TEAM_CHALLENGE))), "{out:?}");

    let mut m = Menu { net: View { cfg: Some(Online::default()), ..View::default() }, ..Menu::default() };
    out.clear();
    m.open_host(TEAM_GAUNTLET, &mut out);
    let Some(Cmd::Host(room)) = cmds(&out).into_iter().next() else { panic!("{out:?}") };
    assert_eq!((room.team, room.doubles, m.net.hosting, m.screen), (TEAM_GAUNTLET, true, true, Screen::Chars));
    assert!(m.net.team.own);
}

/// The lobby's Start: the host's own singles run on its Ladder (not a team run); with a buddy, Play lines up the two
/// people against two computer players of the rung (two looks); the run is saved as the host's singles run, never the
/// team best, and a guest's save is left as it was.
#[test]
fn own_run_played_as_doubles() {
    let mut m = opened(TEAM_GAUNTLET, true, true);
    m.gauntlet.run = Some(singles_run());
    let run = m.gauntlet.run.clone();
    let mut out = Vec::new();
    assert!(m.team_setup(&mut out));
    assert_eq!((m.screen, m.gauntlet.team, m.gauntlet.page), (Screen::Gauntlet, true, Page::Ladder));
    assert_eq!(m.gauntlet.run, run, "the host's own run, not a new team run");
    out.clear();
    m.sel = 0;
    assert!(m.team_gauntlet_step(Press { ok: true, ..Press::default() }, &mut out));
    let c = cmds(&out);
    let Some(Cmd::Lineup(true, seats)) = c.iter().find(|c| matches!(c, Cmd::Lineup(..))) else { panic!("{c:?}") };
    let peers: Vec<&str> = seats.iter().map(|s| s.as_ref().unwrap().peer.as_str()).collect();
    assert_eq!(peers, [HOST, "g", CPU, CPU]);
    let (a, b) = (&seats[2].as_ref().unwrap().pick, &seats[3].as_ref().unwrap().pick);
    assert!((a.char, a.costume) != (b.char, b.costume), "two computer players, not one twice");

    let s = gauntlet::kept(&m, gauntlet::Saved::default());
    assert_eq!((s.run, s.team), (run.clone(), None), "the host's singles run kept, no team best");
    let old = gauntlet::Saved { best: Some(gauntlet::Best { wins: 2, start: 0, top: 1 }), ..gauntlet::Saved::default() };
    let mut guest = opened(TEAM_GAUNTLET, false, true);
    guest.net.room.as_mut().unwrap().run = m.team_wire();
    guest.team_follow(&mut out);
    assert!(guest.net.team.own && guest.gauntlet.team && guest.gauntlet.best.is_none() && !guest.gauntlet.doubles);
    assert_eq!(guest.gauntlet.run, run, "the guest follows the host's run");
    assert_eq!(gauntlet::kept(&guest, old.clone()), old, "a guest's save left alone");
}

/// Nobody joined: the host's Play leaves the lobby and plays the rung alone as before, the run kept; ○ on the Ladder
/// is back in the lobby (the run kept), not giving it up.
#[test]
fn nobody_joined_plays_alone() {
    let mut m = opened(TEAM_GAUNTLET, true, false);
    m.gauntlet.run = Some(singles_run());
    let mut out = Vec::new();
    m.team_setup(&mut out);
    out.clear();
    assert!(m.team_gauntlet_step(Press { back: true, ..Press::default() }, &mut out));
    assert_eq!((m.screen, m.gauntlet.run.is_some()), (Screen::Lobby, false), "pages closed, the run in the save");
    m.gauntlet.run = Some(singles_run());
    m.team_setup(&mut out);
    out.clear();
    m.sel = 0;
    m.team_gauntlet_step(Press { ok: true, ..Press::default() }, &mut out);
    let c = cmds(&out);
    assert!(c.contains(&Cmd::Leave) && !c.iter().any(|c| matches!(c, Cmd::Lineup(..))), "{c:?}");
    assert!(m.net.room.is_none() && !m.net.hosting && !m.gauntlet.team && !m.net.team.own);
    assert_eq!(m.gauntlet.run, Some(singles_run()), "the same run, alone");
    assert!(m.screen != Screen::Gauntlet && m.screen != Screen::Online, "on to the rung's select: {:?}", m.screen);
}

/// Leaving a lobby opened to online is back on the page it came from, the network off.
#[test]
fn leaving_goes_back_to_the_page() {
    for (mode, screen) in [(TEAM_GAUNTLET, Screen::Gauntlet), (TEAM_CHALLENGE, Screen::Challenge)] {
        let mut m = opened(mode, true, true);
        let mut out = Vec::new();
        m.back_to_online(&mut out);
        assert_eq!(m.screen, screen);
        assert!(out.contains(&Effect::Online(Fx::Off)) && m.net.team.open == 0);
    }
}

/// A Challenge singles match with the buddy: doubles, its computer player twice in two looks; a doubles match as it
/// was. Opened to online, a guest's result leaves its save alone.
#[test]
fn challenge_singles_as_doubles() {
    let entry = crate::play::challenge::Entry { id: 2, rank: 0, wins_needed: 1, reward: None, was_cleared: false, cleared_count: 0 };
    let cpu = Cpu { character: 4, costume: None, setup: 9, over: Default::default() };
    let mut s = Setup { entry, doubles: false, court: 1, umpire: 0, sets: 1, games: 4, grade: None, handicap: None, fixed_camera: false, markers_off: false, cpus: vec![cpu] };
    as_doubles(&mut s);
    assert!(s.doubles && s.cpus.len() == 2);
    assert_eq!((s.cpus[1].character, s.cpus[1].setup, s.cpus[1].costume), (4, 9, Some(1)));
    let again = s.clone();
    as_doubles(&mut s);
    assert_eq!(s, again, "a doubles match is left as it is");

    let mut m = opened(TEAM_CHALLENGE, false, true);
    (m.challenge.team, m.challenge.guest, m.challenge.own) = (true, true, true);
    m.challenge.progress = Some(crate::play::challenge::Progress::default());
    m.challenge.setup = Some(s);
    let mut out = Vec::new();
    m.challenge_record(Some((0, vec![[4, 1]])), &mut out);
    assert!(m.challenge.done.as_ref().is_some_and(|d| d.uncounted), "the host's progress, not the guest's");
}

/// The second computer player is another character of the run's rung, the same each time.
#[test]
fn second_foe_from_the_rung() {
    let l = ladder();
    let r = singles_run();
    let f = second_foe(&l, &r);
    assert!(f.0 != r.foe.0 && l.iter().find(|x| x.rank == r.rank).unwrap().picks.contains(&f), "{f:?} vs {:?}", r.foe);
    assert_eq!(second_foe(&l, &r), f);
}

/// B838: the room as the relay keeps it after the host's seat commands.
fn apply(r: &mut Room, fx: &[Effect]) {
    for c in cmds(fx) {
        match c {
            Cmd::Bot(i, p) => r.seats[i] = p.map(|pick| Seat { peer: CPU.into(), pick }),
            Cmd::Swap(a, b) => r.seats.swap(a, b),
            c => panic!("{c:?}"),
        }
        r.ver += 1;
    }
}

/// B838: a Gauntlet lobby opened to online seats the next rung's two computer players in 3P and 4P (the run's foe and
/// its second, as the match plays them), so only 2P is open: the buddy takes it, the lobby is full and a second joiner
/// finds no seat. Nobody takes 3P or 4P: the guest's Swap team, the host's edits, a person carried there.
#[test]
fn gauntlet_lobby_seats_the_next_rung() {
    let mut m = opened(TEAM_GAUNTLET, true, false);
    m.net.team.own = true;
    let l = m.gauntlet_open_ladder();
    let run = Run::new(&l, 1, Some(Char::Disc(3)), 4, 7);
    m.gauntlet.run = Some(run.clone());
    let mut out = Vec::new();
    m.open_seat_foes(&mut out);
    apply(m.net.room.as_mut().unwrap(), &out);
    let r = m.net.room.clone().unwrap();
    let look = |i: usize| r.seats[i].as_ref().map(|s| (s.peer.clone(), s.pick.char, s.pick.costume));
    let second = second_foe(&l, &run);
    assert_eq!(look(2), Some((CPU.into(), run.foe.0.disc().unwrap(), run.foe.1)), "3P: the rung's computer player");
    assert_eq!(look(3), Some((CPU.into(), second.0.disc().unwrap(), second.1)), "4P: its second");
    assert!(look(2) != look(3));
    assert_eq!((r.open(), r.seats[1].is_none()), (1, true), "only 2P open");
    assert_eq!(gauntlet_seats_word(&r), Some("1 seat open"));
    out.clear();
    m.open_seat_foes(&mut out);
    assert!(out.is_empty(), "seated once: {out:?}");

    // the buddy joins into 2P: full, a second joiner (one pick) has no seat to take
    let r = m.net.room.as_mut().unwrap();
    r.names.insert("g".into(), "Bo".into());
    r.seats[1] = Some(Seat { peer: "g".into(), pick: Pick::disc(5, 0) });
    r.ver += 1;
    assert_eq!(r.open(), 0, "a second joiner is turned away: not enough open seats");
    assert_eq!(gauntlet_seats_word(r), Some("Lobby full"));

    // the guest's Swap team never lands on the computer's seats (an ordinary lobby's would)
    let mut guest = opened(TEAM_GAUNTLET, false, true);
    guest.net.room = m.net.room.clone();
    assert_eq!(guest.team_target(1), None);
    guest.net.room.as_mut().unwrap().team = 0;
    assert_eq!(guest.team_target(1), Some(2), "the check is the Gauntlet's");

    // the host's △ / ✕ / L1 on 3P: turned away, no seat command
    for k in [Press { card: true, ..Press::default() }, Press { ok: true, ..Press::default() }, Press { next: true, ..Press::default() }, Press { kind_next: true, ..Press::default() }, Press { ok: true, right: true, ..Press::default() }] {
        m.screen = Screen::Lobby;
        m.sel = m.items().iter().position(|it| *it == super::super::Item::Seat(2)).expect("3P's card");
        out.clear();
        m.lobby_step(k, &mut out);
        assert!(cmds(&out).is_empty() && out.contains(&Effect::Sound(1)), "{k:?}: {out:?}");
    }

    // carried into 4P, the buddy goes back to 2P and 4P gets its computer player again
    let r = m.net.room.as_mut().unwrap();
    r.seats.swap(1, 3);
    r.ver += 1;
    out.clear();
    m.open_seat_foes(&mut out);
    assert_eq!(cmds(&out), [Cmd::Swap(3, 1)]);
    apply(m.net.room.as_mut().unwrap(), &out);
    let r = m.net.room.as_ref().unwrap();
    assert_eq!((r.seats[1].as_ref().unwrap().peer.as_str(), r.seats[3].as_ref().unwrap().peer.as_str()), ("g", CPU));

    // the host's ladder moves on: 3P and 4P follow the next rung
    let mut next = run.clone();
    next.won(&l, [4, 0]);
    m.gauntlet.run = Some(next.clone());
    out.clear();
    m.open_seat_foes(&mut out);
    apply(m.net.room.as_mut().unwrap(), &out);
    let r = m.net.room.as_ref().unwrap();
    assert_eq!((r.seats[2].as_ref().unwrap().pick.char, r.seats[2].as_ref().unwrap().pick.costume), (next.foe.0.disc().unwrap(), next.foe.1));
}

/// B838: no run yet (opened from Setup): 3P and 4P are the start rung's, two looks; a Challenge lobby with no match
/// table (B839: it seats the chosen match's) is left open.
#[test]
fn gauntlet_setup_lobby_seats_the_start_rung() {
    let mut m = opened(TEAM_GAUNTLET, true, false);
    m.net.team.own = true;
    let mut out = Vec::new();
    m.open_seat_foes(&mut out);
    let c = cmds(&out);
    assert!(matches!(c.as_slice(), [Cmd::Bot(2, Some(a)), Cmd::Bot(3, Some(b))] if (a.char, a.costume) != (b.char, b.costume)), "{c:?}");
    let mut m = opened(TEAM_CHALLENGE, true, false);
    m.net.team.own = true;
    out.clear();
    m.open_seat_foes(&mut out);
    assert!(out.is_empty());
}

/// B839: two Challenge matches: 0 singles (one computer player, its look fixed), 1 doubles (a second whose costume is
/// left open).
fn challenge_table() -> std::sync::Arc<Vec<hst_data::challenge::Match>> {
    use hst_data::challenge::Opponent;
    let foe = |ai_row: u8, costume: Option<u8>| Opponent { ai_row, formation: 0, costume, handicap: None, weak_row: None };
    let row = |id: u8, doubles: bool, opponents: Vec<Opponent>| hst_data::challenge::Match {
        id, rank: 0, wins_needed: 1, needs: [None, None], doubles, court: None, sets: 1, games: 4, grade: None, handicap: None,
        reward: None, fixed_camera: false, markers_off: false, opponents,
    };
    std::sync::Arc::new(vec![row(0, false, vec![foe(6, Some(2))]), row(1, true, vec![foe(7, Some(0)), foe(3, None)])])
}

/// B839: a Challenge lobby opened to online from the match list seats the chosen match's computer players in 3P and
/// 4P (a singles match's one in both, the second in its next costume, as the team match plays it), so only 2P is open:
/// the buddy takes it, the lobby is full and a second joiner finds no seat; the guest's Swap team and the host's edits
/// never land on 3P or 4P. A doubles match: its two, a costume left open not the host's own look.
#[test]
fn challenge_lobby_seats_the_match() {
    let mut m = opened(TEAM_CHALLENGE, true, false);
    let t = challenge_table();
    m.challenge.progress = Some(crate::play::challenge::Progress::new(&t));
    m.challenge.table = t;
    m.challenge.at = 0;
    let mut out = Vec::new();
    m.open_seat_foes(&mut out);
    apply(m.net.room.as_mut().unwrap(), &out);
    let r = m.net.room.clone().unwrap();
    let look = |r: &Room, i: usize| r.seats[i].as_ref().map(|s| (s.peer.clone(), s.pick.char, s.pick.costume));
    assert_eq!(look(&r, 2), Some((CPU.into(), 6, 2)), "3P: the match's computer player");
    assert_eq!(look(&r, 3), Some((CPU.into(), 6, 3)), "4P: the same one in its next costume");
    assert_eq!((r.open(), r.seats[1].is_none()), (1, true), "only 2P open");
    assert_eq!(gauntlet_seats_word(&r), Some("1 seat open"));
    out.clear();
    m.open_seat_foes(&mut out);
    assert!(out.is_empty(), "seated once: {out:?}");

    // the buddy joins into 2P: full, a second joiner has no seat to take
    let r = m.net.room.as_mut().unwrap();
    r.names.insert("g".into(), "Bo".into());
    r.seats[1] = Some(Seat { peer: "g".into(), pick: Pick::disc(5, 0) });
    r.ver += 1;
    assert_eq!(r.open(), 0, "a second joiner is turned away: not enough open seats");
    assert_eq!(gauntlet_seats_word(r), Some("Lobby full"));
    let mut guest = opened(TEAM_CHALLENGE, false, true);
    guest.net.room = m.net.room.clone();
    assert_eq!(guest.team_target(1), None, "the guest's Swap team never lands on 3P or 4P");
    for k in [Press { card: true, ..Press::default() }, Press { ok: true, ..Press::default() }, Press { next: true, ..Press::default() }] {
        m.sel = m.items().iter().position(|it| *it == super::super::Item::Seat(3)).expect("4P's card");
        out.clear();
        m.lobby_step(k, &mut out);
        assert!(cmds(&out).is_empty() && out.contains(&Effect::Sound(1)), "{k:?}: {out:?}");
    }

    // the same two the team match's picks give for this match and these people (`team_foes` shares `challenge_foes`)
    let mut s = m.challenge.progress.clone().unwrap().setup(&m.challenge.table, 0, |_| 0);
    as_doubles(&mut s);
    let side = [(3, 1), (5, 0)];
    let r = m.net.room.as_ref().unwrap();
    assert_eq!(challenge_foes(&s, &side, true), Some([r.seats[2].clone().unwrap().pick, r.seats[3].clone().unwrap().pick]));

    // a doubles match: its two computer players, the open costume clear of the host's look (Carol-ish 3, costume 1)
    let mut m = opened(TEAM_CHALLENGE, true, false);
    let t = challenge_table();
    m.challenge.progress = Some(crate::play::challenge::Progress::new(&t));
    m.challenge.table = t;
    m.challenge.at = 1;
    out.clear();
    m.open_seat_foes(&mut out);
    apply(m.net.room.as_mut().unwrap(), &out);
    let r = m.net.room.as_ref().unwrap();
    assert_eq!((look(r, 2), look(r, 3)), (Some((CPU.into(), 7, 0)), Some((CPU.into(), 3, 0))));
}

use super::*;

/// Two machines get the same day's challenge from the same date, another day's differs; every tier is hard (Master
/// or better, no grade under B) and harder than the one before it.
#[test]
fn daily_challenge_same_day_same_tiers() {
    let a = tiers("20261201");
    assert_eq!(a, tiers("20261201"));
    assert_ne!(a, tiers("20261202"));
    assert_eq!(a.len(), TIERS);
    let mut chars: Vec<usize> = a.iter().map(|t| t.foe.0).collect();
    chars.dedup();
    assert_eq!(chars.len(), TIERS, "a different character each tier");
    for (i, t) in a.iter().enumerate() {
        let (rank, stats) = (t.over.rank.unwrap(), t.over.stats.unwrap());
        assert!(rank >= 10 && stats.iter().all(|&g| g >= 4), "tier {i}: {rank} {stats:?}");
        assert!(t.foe.0 < CHARS && t.foe.1 < COSTUMES && (t.court as usize) < COURTS && (t.umpire as usize) < UMPIRES);
        if i > 0 {
            assert!(rank > a[i - 1].over.rank.unwrap());
        }
    }
}

/// A tier's match reaches the match flags with its computer player's override in its slot (match slot 1), one
/// set of the tier's games, singles.
#[test]
fn daily_challenge_flags_carry_the_override() {
    let t = &tiers("20261201")[2];
    let s = setup_of(t);
    let a = super::super::challenge_match::challenge_rules(vec!["--play".into()], &s);
    let f = crate::play::challenge_setup::Flags::from_args(&a);
    assert_eq!(f.cpus[1], t.over);
    assert_eq!(f.words[1].map(|w| w as u8), Some(hst_sim::ai::menu_row(t.foe.0 as u8, t.foe.1 as u8)));
    assert_eq!((s.doubles, s.sets, s.games), (false, 1, t.games));
}

/// The Clubhouse's Daily tile opens the page on tier 1's card; ✕ opens the roster (F58) with the tier's computer
/// player locked, your pick there launches tier 1 with its override in the flags; back from the match unfinished,
/// the run is over and the page up again; ○ goes back.
#[test]
fn daily_challenge_page_launch_and_back() {
    use super::super::Dev;
    let press = |f: fn(&mut Press)| {
        let mut k = Press::default();
        f(&mut k);
        k
    };
    let net = super::super::online::View { cfg: Some(crate::net::Online { name: "Robin".into(), ..Default::default() }), ..Default::default() }; // F85: a set name (a default one asks first)
    let mut m = Menu { screen: Screen::Online, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
    m.daily_open(&mut Vec::new());
    assert!(m.net.daily.open && m.sel == 0);
    m.step(Dev::Keys, press(|k| k.ok = true));
    let t = tiers(&m.net.daily.saved.day)[0].clone();
    assert_eq!((m.screen, m.doubles), (Screen::Chars, false));
    assert!(m.contest_locked(1) && m.players[1].ready && m.players[1].char() == t.foe.0);
    assert_eq!(m.contest_owner(1), Some(("Opponent", "Set by today's tier")));
    m.put(0, Some(Who::Disc(2)));
    let out = m.step(Dev::Keys, press(|k| k.ok = true));
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!((m.screen, m.net.daily.playing, m.doubles, m.players[0].char()), (Screen::Playing, true, false, 2));
    let a = m.daily_flags(m.args(&[]));
    assert_eq!(crate::play::challenge_setup::Flags::from_args(&a).cpus[1], t.over);
    assert!(a.contains(&"--singles".to_string()));
    // F93: a tier always plays with shot markers off (Play's own setting on), and its conditions say so
    assert!(!m.no_marks && a.contains(&"--no-shot-markers".to_string()), "{a:?}");
    m.screen = Screen::Main;
    let mut out = Vec::new();
    assert!(m.daily_frame(&mut out));
    let r = m.net.daily.saved.run.clone().unwrap();
    assert_eq!((r.you, r.cleared, r.over, m.screen, m.net.daily.open), (2, 0, true, Screen::Online, true));
    assert_eq!(m.sel, BOARD_ROW, "the run over: on the Leaderboard");
    assert!(!m.daily_frame(&mut out), "taken once");
    m.step(Dev::Keys, press(|k| k.back = true));
    // F55: no Online menu under it: home
    assert_eq!((m.screen, m.sel, m.net.daily.open), (Screen::Main, m.main_at(super::super::home::Row::Local), false));
}

/// F43: a day's team tiers are the same on every machine: each tier's own computer player and a second one, a
/// different character, both on the tier's override, doubles.
#[test]
fn daily_challenge_team_tiers() {
    assert_eq!(team_pairs("20261201"), team_pairs("20261201"));
    let ts = tiers("20261201");
    for (i, t) in ts.iter().enumerate() {
        let s = team_setup_of("20261201", i).unwrap();
        assert!(s.doubles && s.cpus.len() == 2 && s.cpus.iter().all(|c| c.over == t.over));
        assert_eq!(s.cpus[0].character as usize, t.foe.0);
        assert!(ts.iter().all(|t| t.foe.0 != s.cpus[1].character as usize));
    }
    assert!(team_setup_of("20261201", TIERS).is_none());
}

/// F43: a team run's results go to the team run, not your own; the page stays over the lobby; its entry is the
/// team's (both names, the teammate's character, an id of its own) and a finished one is posted once.
#[test]
fn daily_challenge_team_run() {
    let mut m = Menu::default();
    let _ = m.net.daily.today("20261201");
    m.net.daily.team = true;
    m.daily_team_lined(&[("Ann".into(), 3), ("Bo".into(), 5)]);
    m.net.daily.setup = team_setup_of("20261201", 0);
    m.daily_team_kept();
    assert!(m.net.daily.playing);
    m.daily_record(Some((true, [3, 1], Some(90))));
    assert_eq!((m.screen, m.net.daily.team, m.net.daily.open, m.net.daily.saved.run.clone()), (Screen::Lobby, true, false, None));
    m.daily_team_lined(&[("Cy".into(), 1), ("Di".into(), 2)]);
    m.net.daily.playing = true;
    m.daily_record(Some((false, [2, 3], Some(70))));
    let r = m.net.daily.saved.team.clone().unwrap();
    assert_eq!((r.cleared, r.games, r.over), (1, [5, 4], true));
    let e = m.net.daily.entry_of(&r, Kind::Team, "Ann");
    assert_eq!((e.name.as_str(), e.character, e.partner, e.tiers, e.rating), ("Ann & Bo", 3, Some(5), 1, Some(80)), "the team kept from its first tier");
    assert_eq!(e.id, team_id(&m.net.daily.saved.id));
    assert_ne!(e.id, m.net.daily.saved.id, "beside the player's own entry");
    m.net.daily.board_stock.lock().unwrap().posted_team = Some("20261201".into());
    let left = m.net.daily.today("20261202");
    assert!(left.is_empty(), "a posted team run isn't posted again");
    m.net.daily.saved.team = Some(Run { over: true, team: Some("A & B".into()), partner: Some(1), ..Run::default() });
    let left = m.net.daily.today("20261203");
    assert_eq!(left.len(), 1, "an earlier day's team run left off its board goes on it");
}

/// A run: wins clear tiers and add up the games; a loss ends it (onto the board); a match left unfinished, or one
/// under way when the game closed, ends it too; a new day starts a new run.
#[test]
fn daily_challenge_run() {
    let mut m = Menu::default();
    let _ = m.net.daily.today("20261201");
    m.net.daily.saved.run = Some(Run { you: 3, playing: true, ..Run::default() });
    m.net.daily.playing = true;
    m.daily_record(Some((true, [3, 1], Some(90))));
    m.net.daily.playing = true;
    m.daily_record(Some((true, [3, 2], Some(70))));
    let r = m.net.daily.saved.run.clone().unwrap();
    assert_eq!((r.cleared, r.games, r.over, m.screen), (2, [6, 3], false, Screen::Online));
    let e = m.net.daily.entry("Sunny").unwrap();
    assert_eq!((e.tiers, e.games, e.rating, e.character), (2, [6, 3], Some(80), 3));
    m.daily_record(Some((false, [1, 4], None)));
    assert!(m.net.daily.saved.run.as_ref().unwrap().over);

    let mut d = Daily::default();
    let _ = d.today("20261201");
    d.saved.run = Some(Run { you: 1, playing: true, ..Run::default() });
    assert_eq!(d.today("20261201"), []);
    assert!(d.saved.run.as_ref().unwrap().over, "a match under way at a restart is lost");
    let id = d.saved.id.clone();
    let left = d.today("20261202");
    assert_eq!((d.saved.run.clone(), d.saved.id.clone()), (None, id), "a new day, the same player");
    assert_eq!(left.into_iter().map(|(day, k, modded, r)| (day, k, modded, r.over, r.you)).collect::<Vec<_>>(), [("20261201".into(), Kind::Singles, false, true, 1)], "yesterday's run left off its board goes on it");
    d.saved.run = Some(Run { you: 1, over: true, posted: true, ..Run::default() });
    assert_eq!(d.today("20261203"), [], "a posted run isn't posted again");
}

/// F93: every tier, singles and doubles, plays with shot markers off, and its conditions rows list it.
#[test]
fn daily_tiers_play_with_shot_markers_off() {
    for t in 0..TIERS {
        let s = setup_of(&tiers("20261201")[t]);
        let d = team_setup_of("20261201", t).unwrap();
        for s in [s, d] {
            assert!(s.markers_off);
            assert!(super::super::challenge_match::challenge_rules(vec!["--play".into()], &s).contains(&"--no-shot-markers".to_string()));
            let rows = super::pick::tier_rows(&Menu::default(), &super::super::pointer::tests::text_with_mods(0), t, &s);
            assert!(rows.contains(&("RULES", "Shot markers off".to_string())), "{rows:?}");
        }
    }
}

//! F28: a run's rules (sets, handicaps, Offbeat Rules and First serve) set on the Setup page, kept for every rung's
//! match and saved with the run.

use super::*;
use crate::play::offbeat::Offbeat;

use super::tests_mods::menu_with_mods;

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut k = Press::default();
    f(&mut k);
    k
}

/// The value after `flag` in a match's arguments.
fn flag(a: &[String], flag: &str) -> Option<String> {
    a.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

/// Play's match as the rung launches it (the character select on the run's pick, readied): its arguments.
fn play_rung(m: &mut Menu) -> Vec<String> {
    m.screen = Screen::Gauntlet;
    (m.gauntlet.page, m.sel) = (Page::Ladder, 0);
    m.step(Dev::Keys, press(|p| p.ok = true));
    let out = m.step(Dev::Keys, press(|p| p.ok = true));
    assert!(out.contains(&Effect::Launch), "{out:?}");
    m.args(&[])
}

/// On Setup: ↓↓ into the strip on Sets, ✕ to 3 sets; → Games, → your handicap ✕ (1 weight); → the computer's ✕✕
/// (2 weights); → Offbeat Rules ✕ opens the box: Irregular bounce on, ↓ ×8 First serve from 1P to 2P, ○ closes it. A mod
/// character picked, the run starts with them all; its match, and the next rung's after a win, gets them; the run
/// saved and read back (a resumed run) still does, and Play's own rules stay as they were.
#[test]
fn a_runs_rules_reach_every_rung_and_a_resumed_run() {
    let mut m = menu_with_mods();
    m.first_serve = 0;
    m.sel = m.main_at(home::Row::Gauntlet);
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Setup));
    m.step(Dev::Keys, press(|p| p.down = true));
    m.step(Dev::Keys, press(|p| p.down = true));
    assert_eq!(m.gauntlet_setup_row(), SetupRow::Sets);
    m.step(Dev::Keys, press(|p| p.ok = true));
    m.step(Dev::Keys, press(|p| p.right = true));
    assert_eq!(m.gauntlet_setup_row(), SetupRow::Games);
    m.step(Dev::Keys, press(|p| p.right = true));
    m.step(Dev::Keys, press(|p| p.ok = true));
    m.step(Dev::Keys, press(|p| p.right = true));
    m.step(Dev::Keys, press(|p| p.ok = true));
    m.step(Dev::Keys, press(|p| p.ok = true));
    m.step(Dev::Keys, press(|p| p.right = true));
    assert_eq!(m.gauntlet_setup_row(), SetupRow::Rules);
    // F29: → Mod opponents (a mod character installed), the strip's end: stays; ← back
    m.step(Dev::Keys, press(|p| p.right = true));
    m.step(Dev::Keys, press(|p| p.right = true));
    assert_eq!(m.gauntlet_setup_row(), SetupRow::Mods);
    m.step(Dev::Keys, press(|p| p.left = true));
    assert_eq!(m.gauntlet_setup_row(), SetupRow::Rules);
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert_eq!(m.rules, Some(0));
    m.step(Dev::Keys, press(|p| p.ok = true));
    for _ in 0..8 {
        m.step(Dev::Keys, press(|p| p.down = true));
    }
    assert_eq!(m.gauntlet.rules.serve(2), 1, "B826: First serve shows 1P, the default against the computer");
    m.step(Dev::Keys, press(|p| p.ok = true));
    m.step(Dev::Keys, press(|p| p.back = true));
    assert_eq!((m.rules, m.screen), (None, Screen::Gauntlet), "○ closes the box, the page stays");
    let want = RunRules { sets: 1, handicap: [1, 2], offbeat: Offbeat { irregular: true, ..default() }, first_serve: 2, mods: true };
    assert_eq!(m.gauntlet.rules, want);
    assert_eq!((m.offbeat, m.first_serve), (Offbeat::default(), 0), "Play's own rules untouched");
    assert_eq!(m.gauntlet_strip_rows()[2..], [("SETS", "3".to_string()), ("GAMES", "4".into()), ("HANDICAP", "You 1 weight, COM 2 weights".into()), ("OFFBEAT RULES", "2P serves, Bounce".into())]);
    // ↓ to Start, ✕: the select; 1P on the mod character, ready: the run starts with the rules
    m.step(Dev::Keys, press(|p| p.down = true));
    assert_eq!(m.gauntlet_setup_row(), SetupRow::Go);
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert_eq!(m.screen, Screen::Chars);
    m.put(0, Some(Who::Mod(0)));
    m.step(Dev::Keys, press(|p| p.ok = true));
    let r = m.gauntlet.run.clone().expect("a run");
    assert_eq!((r.rules, r.you.0.clone()), (want, Char::Mod("hst_m".into())));
    let check = |a: &[String], m: &Menu| {
        assert_eq!(flag(a, "--sets").as_deref(), Some("2"), "best of 3: {a:?}");
        assert_eq!(flag(a, "--offbeat").as_deref(), Some("irregular"), "{a:?}");
        assert!(flag(a, "--handicap").is_some(), "{a:?}");
        assert_eq!((m.players[0].handicap, m.players[1].handicap), (1, 2));
        assert_eq!(m.first_server(), (1, true), "2P (the computer player) serves first");
        assert!(a.windows(3).any(|w| w[0] == "--slot-mod" && w[2] == "mods/hst_m"), "the mod character plays: {a:?}");
    };
    let a = play_rung(&mut m);
    check(&a, &m);
    // back from the match won (Play's rules back as they were); the next rung's match the same
    (m.screen, m.offbeat) = (Screen::Main, Offbeat::default());
    let mut out = Vec::new();
    m.gauntlet.playing = false;
    m.gauntlet_rules_restore(); // as `gauntlet_frame` does, back from the match
    assert_eq!(m.first_serve, 0, "Play's First serve put back");
    m.gauntlet_record(0, [6, 2], &mut out);
    assert_eq!(m.gauntlet.run.as_ref().map(|r| (r.wins(), r.rules)), Some((1, want)));
    let a = play_rung(&mut m);
    check(&a, &m);
    // saved and read back in a new session: the resumed run keeps them
    let text = serde_json::to_string(&Saved { run: m.gauntlet.run.clone(), ..default() }).unwrap();
    let back: Saved = serde_json::from_str(&text).unwrap();
    assert_eq!(back.run.as_ref().map(|r| r.rules), Some(want));
    let mut m2 = menu_with_mods();
    m2.gauntlet.run = back.run;
    let a = play_rung(&mut m2);
    check(&a, &m2);
    // the run over, Try again starts from its rules
    let mut out = Vec::new();
    m2.gauntlet.playing = false;
    m2.gauntlet_end(Some([1, 6]), &mut out);
    assert_eq!(m2.gauntlet.rules, want);
}

/// A run saved before run rules reads as the old rules (one set, no handicaps, no Offbeat Rules), and a run without
/// any writes nothing new.
#[test]
fn a_run_saved_before_rules_reads_as_none() {
    let l = ladder(&super::tests::ranks());
    let r = Run::new(&l, 0, Some(Char::Disc(1)), 4, 3);
    let text = serde_json::to_string(&r).unwrap();
    assert!(!text.contains("rules"), "{text}");
    let back: Run = serde_json::from_str(&text).unwrap();
    assert_eq!(back.rules, RunRules::kept(), "F29: and meets mod characters, as it did");
}

/// B826: Setup's First serve shows 1P by default (the run is against the computer) and lists no rule; ✕ steps 1P → 2P
/// → Random → 1P (the default again). Random picked is a rule, and the rung's match really draws among every player on
/// court, the computer's too (all four in doubles); the default leaves the original's start, 1P serving.
#[test]
fn first_serve_shows_1p_and_random_draws_the_court() {
    let mut r = RunRules::default();
    assert_eq!((r.serve(2), r.rules_list(2), r.is_default()), (1, "Off".to_string(), true));
    r.cycle_serve(2);
    assert_eq!((r.first_serve, r.serve(2), r.rules_list(2)), (2, 2, "2P serves".to_string()));
    r.cycle_serve(2);
    assert_eq!((r.serve(2), r.rules_list(2), r.is_default()), (0, "Random serve".to_string(), false));
    r.cycle_serve(2);
    assert_eq!((r.first_serve, r.serve(2)), (0, 1), "Random → 1P: the default again");
    // doubles: 1P → 2P → 3P → 4P → Random; 3P picked, then singles: the default
    for want in [2, 3, 4, 0, 1] {
        r.cycle_serve(4);
        assert_eq!(r.serve(4), want);
    }
    r.first_serve = 3;
    assert_eq!((r.serve(2), r.rules_list(2)), (1, "Off".to_string()), "3P isn't on court in singles");

    let mut m = Menu { seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.first_serve = 0;
    m.gauntlet.run = Some(Run::new(&ladder(&super::tests::ranks()), 0, Some(Char::Disc(1)), 4, 3));
    m.gauntlet_rules_apply();
    assert_eq!((m.first_serve_shown(), m.first_server()), (1, (0, false)), "the default: 1P, the original's start");
    m.gauntlet_rules_restore();
    if let Some(run) = m.gauntlet.run.as_mut() {
        run.rules.cycle_serve(2);
        run.rules.cycle_serve(2);
    }
    m.gauntlet_rules_apply();
    assert_eq!((m.first_serve_shown(), m.first_serve_set()), (0, true), "Random picked reaches the match");
    let drawn: std::collections::BTreeSet<_> = (0..32u64).map(|d| { m.serve_dice = d << 24; m.first_server().0 }).collect();
    assert_eq!(drawn, [0, 1].into(), "the computer player can be drawn");
    m.gauntlet_rules_restore();
    assert_eq!(m.first_serve, 0, "Play's First serve put back");
    m.doubles = true;
    m.gauntlet_rules_apply();
    let drawn: std::collections::BTreeSet<_> = (0..32u64).map(|d| { m.serve_dice = d << 24; m.first_server().0 }).collect();
    assert_eq!(drawn, [0, 1, 2, 3].into(), "doubles: all four");
}

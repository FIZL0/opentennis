//! F30: mod characters in the Gauntlet: on the ladder at their costumes' ranks, open on its character select, played
//! as themselves, and a kept run whose mod character is gone since still loads.

use super::*;

/// Ranks by row as `tests.rs`'s: each character's costumes 0–3 at rank `ch`, 5–8 at `ch + 1`, 4 and 9 at `ch + 2`.
fn ranks() -> Vec<u8> {
    let mut v = vec![0u8; 14 * 6];
    for ch in 0..14 {
        v[ch] = ch as u8;
        v[14 + ch] = ch as u8 + 1;
        v[42 + ch] = ch as u8 + 2;
    }
    v
}

/// An installed mod character: `id`, its body `donor`, its AI row and its costume count.
fn mod_char(id: &str, donor: usize, ai_row: usize, costumes: usize) -> crate::mods::Mod {
    crate::mods::Mod {
        dir: format!("mods/{id}").into(),
        id: id.into(),
        name: format!("Mod {id}"),
        source: String::new(),
        costumes: (0..costumes).map(|k| format!("model/c{k:02}.glb")).collect(),
        donor,
        hand: 1.0,
        base: donor,
        overrides: vec![],
        ai_row,
        texture_face: false,
        no_face: false,
        voice: "voice/".into(),
        motions: None,
        costume_of: None,
        skeleton: None,
        emotes: None,
        voice_takes: None,
        upscale: true,
        build: Default::default(),
    }
}

fn menu_with_mods() -> Menu {
    set_ranks(&ranks());
    let mut m = Menu::default();
    let mut joke = mod_char("joke", 2, 2, 1);
    joke.source = crate::mods::JOKE.into();
    let mut pack = mod_char("pack", 4, 4, 1);
    pack.costume_of = Some(4);
    // body of character 9, AI row 3: it plays (and so ranks) as row 3
    m.mods = vec![mod_char("hst_m", 9, 3, 6), joke, pack];
    m
}

fn mod_pick(id: &str, k: usize) -> (Char, usize) {
    (Char::Mod(id.into()), k)
}

#[test]
fn gauntlet_ladder_has_mod_characters_at_their_rank() {
    let m = menu_with_mods();
    let l = m.gauntlet_ladder();
    // the same rungs as the disc characters alone: a mod's AI row is one of the disc's
    assert_eq!(l.iter().map(|r| r.rank).collect::<Vec<_>>(), ladder(&ranks()).iter().map(|r| r.rank).collect::<Vec<_>>());
    for k in 0..6 {
        let rank = super::super::com_rank(&ranks(), 3, k, false) as u8;
        let on: Vec<u8> = l.iter().filter(|r| r.picks.contains(&mod_pick("hst_m", k))).map(|r| r.rank).collect();
        assert_eq!(on, [rank], "costume {k}");
    }
    // costumes 0–3 at row 3's rank, not the body donor's
    assert!(l[3].picks.contains(&mod_pick("hst_m", 0)) && !l[9].picks.contains(&mod_pick("hst_m", 0)));
    // a joke character (Random leaves them out too) and a costume pack (its disc character's costumes) aren't drawn
    assert!(l.iter().flat_map(|r| &r.picks).all(|p| !matches!(&p.0, Char::Mod(id) if id != "hst_m")));
    // a costume that failed to load isn't either
    let mut m = m;
    m.broken.insert((0, 5));
    assert!(m.gauntlet_ladder().iter().flat_map(|r| &r.picks).all(|p| *p != mod_pick("hst_m", 5)));
    // a team-up's ladder stays the disc characters'
    m.gauntlet.team = true;
    assert!(m.gauntlet_ladder().iter().flat_map(|r| &r.picks).all(|p| matches!(p.0, Char::Disc(_))));
}

#[test]
fn gauntlet_select_allows_mod_characters_and_plays_them() {
    let mut m = menu_with_mods();
    let mut out = Vec::new();
    m.contest_gauntlet(&mut out);
    assert!(!m.contest_barred(0, Some(Who::Mod(0))), "a mod character isn't greyed out");
    assert!(m.contest_barred(0, Some(Who::Mod(2))), "a costume pack is its disc character's costume");
    // 1P on the mod in its third costume, ready: the run is on it
    m.put(0, Some(Who::Mod(0)));
    m.players[0].costume = 2;
    m.step(Dev::Keys, Press { ok: true, ..default() });
    let r = m.gauntlet.run.clone().expect("a run");
    assert_eq!((r.you.clone(), m.gauntlet.page), (mod_pick("hst_m", 2), Page::Ladder));
    // Play: the select reopens on the mod; ready: the match plays it as itself
    m.step(Dev::Keys, Press { ok: true, ..default() });
    assert_eq!((m.screen, m.who(0), m.players[0].costume), (Screen::Chars, Who::Mod(0), 2));
    let out = m.step(Dev::Keys, Press { ok: true, ..default() });
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!((m.pick(0), m.players[0].ready), ((Who::Mod(0), 2), true));
    let a = m.args(&[]);
    assert!(a.windows(3).any(|w| w[0] == "--slot-mod" && w[1] == "0" && w[2] == "mods/hst_m"), "{a:?}");
    // a team-up's select keeps them out (the lobby's other machines may not have it)
    m.gauntlet.team = true;
    m.contest = Some(super::super::contest::Contest::Gauntlet);
    assert!(m.contest_barred(0, Some(Who::Mod(0))));
}

#[test]
fn gauntlet_mod_opponent_plays_as_itself() {
    let mut m = menu_with_mods();
    let l = m.gauntlet_ladder();
    let mut r = Run::new(&l, 3, Some(Char::Disc(0)), 4, 1);
    r.foe = mod_pick("hst_m", 1);
    m.gauntlet.run = Some(r);
    let mut out = Vec::new();
    m.gauntlet_launch(&mut out);
    assert_eq!((m.pick(1), m.players[1].ready), ((Who::Mod(0), 1), true));
    // on the same mod and costume as you: yours its next
    m.gauntlet.run.as_mut().unwrap().you = mod_pick("hst_m", 1);
    m.gauntlet_launch(&mut out);
    assert_eq!((m.pick(0), m.pick(1)), ((Who::Mod(0), 2), (Who::Mod(0), 1)));
    m.gauntlet.run.as_mut().unwrap().you = (Char::Disc(0), 4);
    m.gauntlet_launch(&mut out);
    let a = m.args(&[]);
    assert!(a.windows(3).any(|w| w[0] == "--slot-mod" && w[1] == "1"), "{a:?}");
    // a win against it: its name on the Ladder page, the next drawn from the ladder
    m.gauntlet.playing = false;
    m.gauntlet_record(0, [4, 1], &mut out);
    let b = m.gauntlet.run.as_ref().unwrap().beaten[0].clone();
    assert_eq!(m.gauntlet_name(&b.foe), "Mod hst_m");
}

#[test]
fn gauntlet_saved_run_reads_old_and_survives_a_removed_mod() {
    // a run kept before mod characters could play reads as disc characters
    let old = r#"{"run":{"seed":1,"start":3,"rank":4,"you":[3,0],"foe":[4,1],"games":4,"beaten":[{"rank":3,"foe":2,"games":[4,1]}]},"best":null}"#;
    let s: Saved = serde_json::from_str(old).unwrap();
    let r = s.run.unwrap();
    assert_eq!((r.you, r.foe, r.beaten[0].foe.clone()), ((Char::Disc(3), 0), (Char::Disc(4), 1), Char::Disc(2)));
    // a mod run round-trips by the mod's id
    let mut m = menu_with_mods();
    let l = m.gauntlet_ladder();
    let mut r = Run::new(&l, 3, Some(Char::Mod("hst_m".into())), 4, 5);
    r.foe = mod_pick("hst_m", 4);
    r.won(&l, [4, 2]);
    r.foe = mod_pick("hst_m", 1);
    let text = serde_json::to_string(&Saved { run: Some(r.clone()), best: None, team: None }).unwrap();
    assert!(text.contains("\"hst_m\""), "{text}");
    let back: Saved = serde_json::from_str(&text).unwrap();
    assert_eq!(back.run.as_ref(), Some(&r));
    // the mod uninstalled: the run opens, you on a disc character, the next computer player drawn again
    m.mods.clear();
    m.gauntlet.run = back.run;
    let mut out = Vec::new();
    m.gauntlet_open(&mut out);
    let r = m.gauntlet.run.clone().expect("still on");
    assert!(matches!(r.you, (Char::Disc(c), 0) if c < CHARS), "{r:?}");
    assert!(matches!(r.foe.0, Char::Disc(_)) && m.gauntlet_ladder()[rung_of(&m.gauntlet_ladder(), r.rank)].picks.contains(&r.foe), "{r:?}");
    assert_eq!((m.screen, m.gauntlet.page, r.wins()), (Screen::Gauntlet, Page::Ladder, 1));
    assert_eq!(m.gauntlet_name(&r.beaten[0].foe), "Removed character");
    // and plays on: Play, ready, launched
    m.sel = 0;
    m.step(Dev::Keys, Press { ok: true, ..default() });
    let out = m.step(Dev::Keys, Press { ok: true, ..default() });
    assert!(out.contains(&Effect::Launch), "{out:?}");
    // a run over on it draws without a mod (faces fall back)
    assert_eq!(faces(&m).len(), 2);
    // a mod still installed but its costume gone (an update with fewer): you on its first, the opponent drawn again
    let mut m = menu_with_mods();
    let mut r = Run::new(&m.gauntlet_ladder(), 3, Some(Char::Mod("hst_m".into())), 4, 5);
    (r.you.1, r.foe) = (5, mod_pick("hst_m", 4));
    m.mods[0].costumes.truncate(2);
    m.gauntlet.run = Some(r);
    m.gauntlet_open(&mut Vec::new());
    let r = m.gauntlet.run.clone().unwrap();
    assert_eq!(r.you, mod_pick("hst_m", 0));
    assert_ne!(r.foe, mod_pick("hst_m", 4));
}

//! Menu tests: roster mods.
use super::*;

/// B306: one roster, no filters: Random, the disc's 14, every mod. B375: 1P's □ / Tab swaps Singles ↔ Doubles,
/// 2P becoming 1P's partner and back; nobody else's does (B361: they change it by joining and leaving).
#[test]
fn one_roster() {
    let from = |i: usize, s: &str| crate::mods::Mod { id: format!("m{i}"), source: s.into(), costumes: vec!["a".into()], ..fake_mod(i) };
    let mut m = Menu { screen: Screen::Chars, mods: vec![from(0, "Golf"), from(1, ""), from(2, "Get a Grip"), from(3, "Golf")], seats: [Some(Dev::Keys), Some(Dev::Keys), None, None], ..default() };
    let r = m.roster();
    assert_eq!(r.len(), 1 + CHARS + 4);
    assert_eq!((r[0], r[1], r[CHARS + 1]), (None, Some(Who::Disc(GRID[0].0)), Some(Who::Mod(0))));
    let was = m.players;
    // F25: nobody's □ swaps Singles / Doubles (Play's mode list picked it), 1P's included
    m.step(Dev::Keys, press(|p| &mut p.page));
    assert_eq!((m.doubles, m.seats), (false, [Some(Dev::Keys), Some(Dev::Keys), None, None]));
    assert_eq!(m.players[..2], was[..2]);
    let pad = Dev::Pad(Entity::from_raw_u32(5).unwrap());
    m.seats[1] = Some(pad);
    m.step(pad, press(|p| &mut p.page));
    assert_eq!((m.doubles, m.seats), (false, [Some(Dev::Keys), Some(pad), None, None]));
    // the shown player: the one who pressed last while picking
    m.step(Dev::Keys, press(|p| &mut p.right));
    assert_eq!(m.shown(), 0);
}

/// The custom page: Tab switches it, a mod's costumes wrap at its own count, a readied mod costume is closed to
/// the others, and the match gets the donor in `--chars` and the mod's folder per slot.
#[test]
fn custom_page_picks_a_mod() {
    let fake = |id: &str, donor: usize, costumes: usize| crate::mods::Mod {
        dir: format!("mods/{id}").into(),
        id: id.into(),
        name: id.into(),
        source: String::new(),
        costumes: (0..costumes).map(|c| format!("model/c{c:02}.glb")).collect(),
        donor,
        hand: 1.0,
        base: donor,
        overrides: vec![],
        ai_row: donor,
        texture_face: false,
        no_face: false,
        voice: "voice/".into(),
        motions: None,
        costume_of: None,
        skeleton: None,
        emotes: None, voice_takes: None,
        upscale: true,
        build: Default::default(),
    };
    let ok = press(|p| &mut p.ok);
    let mut m = Menu { mods: vec![fake("a", 5, 2), fake("b", 9, 1)], ..default() };
    m.step(Dev::Keys, ok); // Local, singles
    add_com(&mut m);
    // B306: the mods follow the disc roster on the one grid; everyone onto the first mod
    m.put(0, Some(Who::Mod(0)));
    m.put(1, Some(Who::Mod(0)));
    assert!(m.players[0].modded && m.players[1].modded);
    m.step(Dev::Keys, press(|p| &mut p.next));
    m.step(Dev::Keys, press(|p| &mut p.next));
    assert_eq!(m.players[0].costume, 0, "mod a has 2 costumes");
    m.step(Dev::Keys, ok); // 1P: a, costume 1
    // the computer's 2P on a costume 1 too: moved on to costume 2; down to b, then back up: costume 2 again
    assert!(!m.blocked(1));
    assert_eq!(m.players[1].costume, 1);
    // B799: the cursor moves, the computer's card stays until ✕
    m.step(Dev::Keys, press(|p| &mut p.down));
    assert_eq!((m.grid_cell(1), m.who(1)), (Some(Who::Mod(1)), Who::Mod(0)));
    m.step(Dev::Keys, press(|p| &mut p.down)); // the list ends
    assert_eq!(m.grid_cell(1), Some(Who::Mod(1)));
    m.step(Dev::Keys, press(|p| &mut p.left));
    m.step(Dev::Keys, press(|p| &mut p.prev));
    assert_eq!(m.players[1].costume, 1, "L1 passes the taken costume 1");
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
    let a = m.args(&[]);
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    assert_eq!((flag("--chars"), flag("--outfits")), ("5,5".into(), "0,1".into()));
    let mods: Vec<_> = a.windows(3).filter(|w| w[0] == "--slot-mod").map(|w| (w[1].clone(), w[2].clone())).collect();
    assert_eq!(mods, [("0".into(), "mods/a".into()), ("1".into(), "mods/a".into())]);
    // back off the strip: the last computer player picks again where it was
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert!(m.players[1].modded && !m.players[1].ready && m.players[0].ready);
    // M1n: a costume whose model failed to load is passed by L1 / R1 and can't be readied on
    let mut m = Menu { mods: vec![fake("c", 3, 3)], ..default() };
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, ok); // F8: Singles on Local's mode list
    m.put(0, Some(Who::Mod(0)));
    m.broken.insert((0, 1));
    m.step(Dev::Keys, press(|p| &mut p.next));
    assert_eq!(m.players[0].costume, 2);
    m.step(Dev::Keys, press(|p| &mut p.next));
    m.step(Dev::Keys, press(|p| &mut p.next));
    assert_eq!(m.players[0].costume, 2, "0 → 2 → 0 → 2");
    m.players[0].costume = 1;
    assert!(m.blocked(0));
    // every costume broken: the cursor steps off its tile, and ←→ passes it
    m.broken.extend([(0, 0), (0, 2)]);
    m.step_off(0);
    assert_ne!(m.cell(0), Some(Who::Mod(0)));
    assert!(m.full(0, Some(Who::Mod(0))));
}

/// M1: a costume pack (`costume_of`) adds its costumes after the disc character's own on L1 / R1; picked, the match
/// plays that disc character in the pack's model (`--slot-mod`, the pack's costume number).
#[test]
fn costume_pack_extends_a_disc_character() {
    let pack = |id: &str, of: usize, n: usize| crate::mods::Mod {
        dir: format!("mods/{id}").into(),
        id: id.into(),
        name: id.into(),
        source: String::new(),
        costumes: (0..n).map(|c| format!("model/c{c:02}.glb")).collect(),
        donor: of,
        hand: 1.0,
        base: of,
        overrides: vec![],
        ai_row: of,
        texture_face: false,
        no_face: false,
        voice: "voice/".into(),
        motions: None,
        costume_of: Some(of),
        skeleton: None,
        emotes: None, voice_takes: None,
        upscale: true,
        build: Default::default(),
    };
    // Ashley (grid 0, character 0) gets 2 + 1 more; Cody none
    let m = Menu { mods: vec![pack("x", 0, 2), pack("y", 1, 3), pack("z", 0, 1)], ..default() };
    assert_eq!((m.costumes(Who::Disc(0)), m.costumes(Who::Disc(1)), m.costumes(Who::Disc(2))), (13, 13, 10));
    assert_eq!(m.resolve(Who::Disc(0), 9), (Who::Disc(0), 9));
    assert_eq!(m.resolve(Who::Disc(0), 11), (Who::Mod(0), 1));
    assert_eq!(m.resolve(Who::Disc(0), 12), (Who::Mod(2), 0));
    let ok = press(|p| &mut p.ok);
    let mut m = m;
    m.step(Dev::Keys, ok);
    add_com(&mut m);
    m.step(Dev::Keys, press(|p| &mut p.right)); // B346: from Random onto Ashley
    m.step(Dev::Keys, press(|p| &mut p.prev)); // 0 → 12: pack z's only costume
    assert_eq!(m.pick(0), (Who::Mod(2), 0));
    m.step(Dev::Keys, ok);
    // the computer's 2P on the same pack costume: closed
    m.players[1].costume = 12;
    assert!(m.blocked(1));
    m.players[1].costume = 10;
    m.step(Dev::Keys, ok);
    let a = m.args(&[]);
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    assert_eq!((flag("--chars"), flag("--outfits")), ("0,0".into(), "0,0".into()));
    let mods: Vec<_> = a.windows(3).filter(|w| w[0] == "--slot-mod").map(|w| (w[1].clone(), w[2].clone())).collect();
    assert_eq!(mods, [("0".into(), "mods/z".into()), ("1".into(), "mods/x".into())]);
}

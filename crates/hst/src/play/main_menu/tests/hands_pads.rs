//! Menu tests: hands pads.
use super::*;
use Effect::*;

/// A third device makes the local roster doubles, across the net from 1P and 2P; □ moves a non-1P human to the other
/// team (onto a computer's seat, picks following), 1P's □ stays Singles / Doubles.
#[test]
fn doubles_team_switch() {
    let (ok, page) = (press(|p| &mut p.ok), press(|p| &mut p.page));
    let (a, b) = (Dev::Pad(Entity::from_raw_u32(1).unwrap()), Dev::Pad(Entity::from_raw_u32(2).unwrap()));
    let mut m = Menu::default();
    m.local_start(Dev::Keys, &mut Vec::new());
    m.step(a, ok);
    m.step(b, ok);
    assert!(m.doubles);
    assert_eq!(m.seats, [Some(Dev::Keys), Some(a), Some(b), None]);
    m.players[2].cursor = 5;
    m.step(b, page);
    assert_eq!(m.seats, [Some(Dev::Keys), Some(a), Some(b), None], "no computer seat on 1P's team: stays");
    m.step(a, page);
    assert_eq!(m.seats, [Some(Dev::Keys), None, Some(b), Some(a)], "a to the other team");
    m.step(b, page);
    assert_eq!((m.seats, m.players[1].cursor), ([Some(Dev::Keys), Some(b), None, Some(a)], 5), "b joins 1P, pick with it");
    m.step(Dev::Keys, page);
    assert!(m.doubles, "F25: 1P's □ doesn't swap the mode");
}

/// B79: Select flips the hand. Ashley (right) + Select and Will (left) + Select go to the match as
/// `--swap-hands 1,1`, and the match starts with her left-handed and him right-handed (the AI's strong side stays
/// TParam's). The match half needs the ISO at the repository root (skipped without it).
#[test]
fn select_swaps_the_hand() {
    let ok = press(|p| &mut p.ok);
    let hand = press(|p| &mut p.hand);
    let mut m = Menu::default();
    m.step(Dev::Keys, ok);
    add_com(&mut m);
    m.step(Dev::Keys, press(|p| &mut p.right)); // B346: from Random onto Ashley
    assert_eq!(m.who(0), Who::Disc(0), "Ashley");
    m.step(Dev::Keys, hand);
    m.step(Dev::Keys, hand);
    assert!(!m.players[0].swap, "a second press flips it back");
    m.step(Dev::Keys, hand);
    m.step(Dev::Keys, ok);
    assert!(m.players[0].swap && m.players[0].ready);
    // 1P drives the computer's 2P now: Will
    m.players[1].cursor = 13;
    assert_eq!(m.who(1), Who::Disc(11));
    m.step(Dev::Keys, hand);
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
    let a = m.args(&[]);
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    assert_eq!((flag("--chars"), flag("--swap-hands")), ("0,11".into(), "1,1".into()));
    assert!(!Menu::default().args(&[]).contains(&"--swap-hands".to_string()));

    const ISO: &str = hst_data::fixture::ISO_PATH;
    if !hst_data::fixture::has_iso() {
        return;
    }
    let cli = crate::parse(std::iter::once(ISO.to_string()).chain(a));
    // every player a bot
    crate::play::AUTOPLAY.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(cli.args).insert_resource(cli.swap_hands);
    app.init_resource::<super::super::super::Pads>().init_resource::<super::super::super::tick_input::TickPads>();
    app.world_mut().spawn((crate::GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, super::super::super::setup);
    app.update();
    let g = app.world().resource::<super::super::super::Game>();
    assert_eq!(g.chars[..2], [0, 11]);
    assert_eq!([g.players[0].hand, g.players[1].hand], [-1.0, 1.0], "Ashley left-handed, Will right-handed");
    assert_eq!([g.reaches[0].hand, g.reaches[1].hand], [-1.0, 1.0], "the contact search's forehand side follows");
    assert_eq!(g.strong_hand[..2], [1.0, -1.0], "the AI's strong side is TParam's");
}

#[test]
fn real_pad_replaces_a_lone_touch_pad() {
    let [t, a] = [4, 5].map(|n| Entity::from_raw_u32(n).unwrap());
    let mut m = Menu { seats: [Some(Dev::Pad(t)), None, None, None], ..default() };
    assert!(m.pad_replaces_touch());
    // beside another human it stays
    m.seats[1] = Some(Dev::Pad(a));
    assert!(!m.pad_replaces_touch());
    // the controller screen with a seat open: the pad joins it instead
    (m.seats[1], m.screen) = (None, Screen::Assign);
    assert!(!m.pad_replaces_touch());
    m.bots[1] = true;
    assert!(m.pad_replaces_touch());
}

#[test]
fn real_pad_takes_touch_seat() {
    let [t, a, b] = [4, 5, 6].map(|n| Entity::from_raw_u32(n).unwrap());
    let mut m = Menu { seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.pad_takes_touch_seat(Dev::Pad(a), &[a]);
    assert_eq!(m.seats[..2], [Some(Dev::Pad(a)), None]);
    // a second real pad doesn't take it from the first
    m.pad_takes_touch_seat(Dev::Pad(b), &[a, b]);
    assert_eq!(m.seats[..2], [Some(Dev::Pad(a)), None]);
    // 1P on the on-screen pad, hidden once a real one is in
    m.seats = [Some(Dev::Pad(t)), None, None, None];
    m.pad_takes_touch_seat(Dev::Pad(a), &[a]);
    assert_eq!(m.seats[0], Some(Dev::Pad(a)));
    // a pad already on 2P stays there
    m.seats = [Some(Dev::Keys), Some(Dev::Pad(b)), None, None];
    m.pad_takes_touch_seat(Dev::Pad(b), &[b]);
    assert_eq!(m.seats[..2], [Some(Dev::Keys), Some(Dev::Pad(b))]);
}

#[test]
fn messages_parse() {
    let mut d = vec![2, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0];
    d.extend(b"\x07\x7fA\0\x07\x7f\xe9\0");
    assert_eq!(messages(&d), ["A", "é"]);
}

/// The COM cards' rank pill and the hand tag, against the original's doubles select in PCSX2 (2026-10-12, slot
/// 2): JJ in costume 1 and 2 "Tennis Lv 4", Cody in costume 1 "Tennis Lv 5"; Carol and Will left-handed.
#[test]
fn com_ranks_and_hands() {
    let Ok(mut iso) = hst_data::fixture::iso() else { return };
    let pc = iso.read("PCDATA/PCDATA.XB").unwrap();
    let pc = Archive::parse(&pc).unwrap();
    let csv = |name: &str| pc.read(pc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with(name)).unwrap()).unwrap();
    let ranks: Vec<u8> = hst_sim::ai::AiParams::table(&csv("aiparam.csv")).iter().map(|r| r.rank).collect();
    assert_eq!([(5, 1), (5, 0), (1, 0)].map(|(c, k)| com_rank(&ranks, c, k, true)), [1, 1, 0]);
    let hands = hands(&csv("tparam.csv"));
    assert_eq!((0..14).filter(|&c| hands[c] < 0.0).collect::<Vec<_>>(), [6, 11]);
}

/// B798: the menus' pills, boxes and face discs are whole rounded quads, one per layer (nothing to split into a
/// seam), at the shared shapes' boxes (`pill::pill_layers`, `pill::box_layers`), rounded at least half their height.
#[test]
fn menu_pills_are_whole_quads() {
    let t = Text { msg: Vec::new(), glyphs: default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    let mut d = Draw { out: Vec::new(), text: &t, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    let rect = [101.3, 77.7, 183.9, 31.4];
    d.pill_at(rect, [[30.0; 3], WHITE, [10.0; 3]], 90.0);
    assert_eq!(d.out.len(), 3);
    for (q, r) in d.out.iter().zip(super::super::super::pill::pill_layers(rect)) {
        assert_eq!((q.tex, q.dst, q.alpha, q.rim), (Tex::Solid, r, 90.0, 0.0));
        assert!(q.round.iter().all(|&c| c >= r[3] / 2.0));
    }
    d.out.clear();
    d.box3(rect, 12.0, [Some([30.0; 3]), None, Some([10.0; 3])], 128.0);
    let bands = super::super::super::pill::box_layers(rect, 12.0);
    assert_eq!(d.out.iter().map(|q| (q.tex, q.dst, q.round[0], q.rim)).collect::<Vec<_>>(), [(Tex::Solid, bands[0].rect, bands[0].radius, bands[0].width.unwrap()), (Tex::Solid, bands[2].rect, bands[2].radius, 0.0)]);
    d.out.clear();
    d.disc([10.0, 10.0, 20.0, 20.0], WHITE);
    assert!(d.out.len() == 1 && d.out[0].tex == Tex::Solid && d.out[0].round[0] >= 10.0);
}

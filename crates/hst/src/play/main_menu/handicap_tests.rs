use super::*;
use bevy::prelude::{App, AssetApp, AssetPlugin, Entity, Image, Mesh, MinimalPlugins, StandardMaterial, Startup, Transform, Visibility, With, default};

fn net(fx: &[Effect]) -> Vec<crate::net::Cmd> {
    fx.iter().filter_map(|e| if let Effect::Online(super::super::online::Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect()
}

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut k = Press::default();
    f(&mut k);
    k
}

/// The sheet's grades as the disc gives them, for a menu test with no tables.
fn give_grades(m: &mut Menu, g: [u8; 5]) {
    let s = m.sheet.as_mut().expect("a sheet");
    (s.base, s.stock) = (Some(g), Some(g));
}

/// F105b: the pills say what changed.
#[test]
fn a_handicap_pill_says_what_changed() {
    let mut h = Handicap::default();
    assert_eq!(summary(&h), "No handicap");
    h.assist = true;
    assert_eq!(summary(&h), "Sweet-spot assist");
    h.assist = false;
    h.grades[4] = Grade::At(2);
    assert_eq!(summary(&h), "Footwork D");
    h.grades[0] = Grade::At(5);
    assert_eq!(summary(&h), "2 stats changed");
    h.grades = [Grade::At(4); 5];
    h.assist = true;
    assert_eq!(summary(&h), "All B · Assist");
    assert_eq!(summary(&Handicap { grades: [Grade::Down(2); 5], assist: false }), "2 grades down");
    assert_eq!(summary(&Handicap { grades: [Grade::Down(1); 5], assist: false }), "1 grade down");
}

/// F105b: All five over mixed grades goes to the lowest (←) or the highest (→), over even ones a step; a grade back
/// at the card's own is the character's again; kept, five lowered alike are that many down.
#[test]
fn the_all_five_row_and_how_a_handicap_is_kept() {
    let base = [3, 4, 2, 5, 3];
    let mut h = Handicap::default();
    assert!(step_row(&mut h, base, ALL, -1));
    assert_eq!(h.grades, [Grade::At(2), Grade::At(2), Grade::Own, Grade::At(2), Grade::At(2)]);
    assert!(step_row(&mut h, base, ALL, 1));
    assert_eq!(h.grades, [Grade::Own, Grade::At(3), Grade::At(3), Grade::At(3), Grade::Own], "even: a step up");
    let mut h = Handicap::default();
    assert!(step_row(&mut h, base, 4, -1) && step_row(&mut h, base, 4, 1));
    assert!(h.is_none(), "back at its own: the character's");
    let mut top = Handicap { grades: [Grade::At(6); 5], assist: false };
    assert!(!step_row(&mut top, base, ALL, 1), "S is the top");
    let even = [3; 5];
    let mut d = Handicap::default();
    step_row(&mut d, even, ALL, -1);
    step_row(&mut d, even, ALL, -1);
    assert_eq!(kept(d, even, Some(even)).grades, [Grade::At(1); 5], "all alike: the grade");
    let mut d = Handicap::default();
    (0..5).for_each(|k| _ = step_row(&mut d, base, k + 1, -1));
    assert_eq!(kept(d, base, Some(base)), Handicap { grades: [Grade::Down(1); 5], assist: false });
    assert_eq!(kept(d, base, Some([6; 5])).grades[0], Grade::At(2), "the card's grades aren't the character's: the grade");
}

/// F105b: 1P's △ on a ready card opens its sheet (another pad's does nothing); ←→ step, ○ closes unsaved, □ resets,
/// ✕ saves; the match gets it by match slot.
#[test]
fn the_confirm_screen_sets_each_players_handicap() {
    let pad = Dev::Pad(Entity::from_raw_u32(7).unwrap());
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), Some(pad), None, None], doubles: true, ..default() };
    for p in &mut m.players {
        p.ready = true;
    }
    let tri = press(|k| k.card = true);
    m.sel = CONFIRM_ROWS + 2;
    m.step(pad, tri);
    assert_eq!(m.sheet, None, "2P's △ opens nothing");
    m.step(Dev::Keys, tri);
    assert_eq!(m.sheet.map(|s| s.p), Some(2), "1P's on a computer's card");
    assert!(super::super::legend::acts(&m, Dev::Keys).iter().any(|(_, w)| w == "Cancel"));
    give_grades(&mut m, [3; 5]);
    let (left, down) = (press(|k| k.left = true), press(|k| k.down = true));
    m.step(Dev::Keys, left);
    m.step(pad, press(|k| k.back = true));
    assert!(m.sheet.is_some(), "another pad's ○ doesn't close it");
    m.step(Dev::Keys, press(|k| k.back = true));
    assert_eq!((m.sheet, m.players[2].handicap), (None, Handicap::default()), "○: unsaved");
    m.step(Dev::Keys, tri);
    give_grades(&mut m, [3; 5]);
    m.step(Dev::Keys, left);
    m.step(Dev::Keys, left);
    (0..6).for_each(|_| _ = m.step(Dev::Keys, down));
    assert_eq!(m.sheet.unwrap().row, ASSIST);
    m.step(Dev::Keys, press(|k| k.right = true));
    m.step(Dev::Keys, press(|k| k.ok = true));
    assert_eq!(m.players[2].handicap, Handicap { grades: [Grade::At(1); 5], assist: true });
    // □ back to default, kept only by ✕ / △; the player stays
    m.step(Dev::Keys, tri);
    m.step(Dev::Keys, press(|k| k.page = true));
    assert!(m.players[2].handicap.assist, "□ alone keeps nothing");
    m.step(Dev::Keys, tri);
    assert!(m.players[2].handicap.is_none() && m.players[2].ready && m.sheet.is_none());
    m.players[2].handicap = Handicap { grades: [Grade::Down(2); 5], assist: false };
    m.players[0].handicap.assist = true;
    let a = m.args(&[]);
    let flag = |f: &str| a.iter().position(|x| x == f).map(|i| a[i + 1].clone());
    // menu player 2 (1P's partner, a computer) is match slot 1
    let words = flag("--handicap").unwrap();
    let w: Vec<&str> = words.split(',').collect();
    assert_eq!((w.len(), w[2], w[3]), (4, "0", "0"));
    assert_eq!(Handicap::parse(w[1]), Some(m.players[2].handicap));
    assert_eq!(Handicap::parse(w[0]), Some(m.players[0].handicap));

    const ISO: &str = hst_data::fixture::ISO_PATH;
    if !hst_data::fixture::has_iso() {
        return;
    }
    let cli = crate::parse([ISO, "--play", "--singles", "--chars", "0,6", "--handicap", "1,2"].into_iter().map(String::from));
    crate::play::AUTOPLAY.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(cli.args).insert_resource(cli.swap_hands).insert_resource(cli.handicaps);
    app.init_resource::<super::super::super::Pads>().init_resource::<super::super::super::tick_input::TickPads>();
    app.world_mut().spawn((crate::GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, super::super::super::setup);
    app.update();
    let g = app.world().resource::<super::super::super::Game>();
    assert_eq!([0, 1].map(|i| crate::play::handicap::weights(g, i)), [1, 2]);
    let parts = app.world_mut().query_filtered::<Entity, With<crate::character::WornGs>>().iter(app.world()).count();
    assert!(parts > 0 && parts.is_multiple_of(3), "one weight's parts on Ashley, two on Carol: {parts}");
}

/// F105b: online the host's △ on a taken seat's card opens its sheet, whose save sends the grades to the room (the
/// old weights cleared); a guest's △ opens none, nor the host's on an open seat.
#[test]
fn the_lobby_host_sets_each_players_handicap() {
    use super::super::online::{Go, sample};
    use crate::net::Cmd;
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    (m.net.me, m.seats[0], m.net.go) = ("host".into(), Some(Dev::Keys), Some(Go::Host));
    let tri = press(|k| k.card = true);
    m.sel_seat(3);
    assert!(net(&m.step(Dev::Keys, tri)).is_empty() && m.sheet.is_none() || m.lobby_handicaps(3), "an open seat");
    m.sel_seat(1);
    assert!(super::super::legend::acts(&m, Dev::Keys).iter().any(|(_, w)| w == "Handicap"));
    m.step(Dev::Keys, tri);
    assert_eq!(m.sheet.map(|s| s.p), Some(1));
    give_grades(&mut m, [3; 5]);
    m.net.room.as_mut().unwrap().seats[1].as_mut().unwrap().pick.handicap = 2;
    for k in [press(|k| k.up = true), press(|k| k.left = true), press(|k| k.up = true), press(|k| k.right = true)] {
        m.step(Dev::Keys, k);
    }
    let sent = net(&m.step(Dev::Keys, tri));
    let h = Handicap { grades: [Grade::Own, Grade::Own, Grade::Own, Grade::Own, Grade::At(4)], assist: true };
    assert_eq!(sent, vec![Cmd::Grades(1, h), Cmd::Handicap(1, 0)]);
    assert_eq!(m.sheet, None);
    let seat = m.net.room.as_mut().unwrap().seats[1].as_mut().unwrap();
    (seat.pick.handicap, seat.pick.grades) = (0, h);
    assert_eq!(m.handicap_of(1), h, "the room's");
    m.net.hosting = false;
    m.step(Dev::Keys, tri);
    assert_eq!(m.sheet, None, "a guest's");
}

/// F105b: the host's tap on a lobby card's handicap pill (over the card's own hit) opens that player's sheet; a
/// guest's cards have no such tap.
#[test]
fn a_tap_on_a_lobby_pill_opens_the_sheet() {
    use super::super::online::{Go, sample};
    use super::super::pointer::{Act, hit_at, tests::hits};
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    sample(&mut m);
    (m.net.me, m.seats[0], m.net.go) = ("host".into(), Some(Dev::Keys), Some(Go::Host));
    let taken: Vec<usize> = (0..4).filter(|&i| m.lobby_handicaps(i)).collect();
    assert!(taken.len() >= 2 && taken.contains(&0), "{taken:?}");
    for i in taken {
        m.sheet = None;
        let row = m.seat_row(i).unwrap();
        let h = hits(&m).0;
        let pill = h.iter().find(|h| h.act == Act::Row(row, open())).unwrap_or_else(|| panic!("seat {i}: no pill"));
        let [x, y, w, hh] = pill.rect;
        let at = hit_at(&h, bevy::prelude::Vec2::new((x + w / 2.0) / 640.0, (y + hh / 2.0) / 448.0), 4.0 / 3.0, 1.0, 0.0);
        assert_eq!(at, Some(pill.act), "seat {i}: the pill on top");
        m.point(Dev::Keys, pill.act, true);
        assert_eq!(m.sheet.map(|s| s.p), Some(i), "seat {i}");
    }
    m.sheet = None;
    m.net.hosting = false;
    assert!(!hits(&m).0.iter().any(|h| matches!(h.act, Act::Row(_, k) if k == open())), "a guest's");
}

/// F105b: on the Ready to play? screen every ready card has its handicap pill; 1P's tap on one opens that card's
/// sheet; another person's card says who sets it.
#[test]
fn a_tap_on_a_confirm_pill_opens_the_sheet() {
    use super::super::pointer::{Act, tests::hits};
    let pad = Dev::Pad(Entity::from_raw_u32(7).unwrap());
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    for p in &mut m.players {
        p.ready = true;
    }
    let pills: Vec<_> = hits(&m).0.into_iter().filter(|h| matches!(h.act, Act::Row(_, k) if k == open())).collect();
    assert_eq!(pills.len(), 2, "{pills:?}");
    m.point(Dev::Keys, Act::Row(CONFIRM_ROWS + 1, open()), true);
    assert_eq!(m.sheet.map(|s| s.p), Some(1));
    m.sheet = None;
    m.point(pad, Act::Row(CONFIRM_ROWS + 1, open()), true);
    assert_eq!(m.sheet, None, "2P's tap opens nothing");
}

/// F105b: another device's pointer can't work 1P's open sheet.
#[test]
fn only_1ps_pointer_works_the_sheet() {
    let pad = Dev::Pad(Entity::from_raw_u32(7).unwrap());
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    m.players.iter_mut().for_each(|p| p.ready = true);
    m.open_sheet(1, &mut vec![]);
    m.point(pad, super::super::pointer::Act::Press(press(|k| k.back = true)), true);
    assert!(m.sheet.is_some(), "2P's tap on Cancel does nothing");
    m.point(Dev::Keys, super::super::pointer::Act::Press(press(|k| k.back = true)), true);
    assert!(m.sheet.is_none());
}

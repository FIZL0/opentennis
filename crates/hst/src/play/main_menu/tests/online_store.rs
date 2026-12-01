//! Menu tests: online and store.
use super::*;
use Effect::*;

/// B553: back from an online match (`online.rs` `launch`'s way back keeps the menu on its lobby): the menu starts
/// on that lobby with its seats, picks and connection state, not on the home screen or the sample lobby.
/// B795: online, a controller's presses reach only the focused window (two windows on one machine shared one
/// pad, so a guest's □ also switched the host's Singles lobby to doubles); the keyboard, and offline menus, as before.
#[test]
fn online_singles_pad_only_drives_the_focused_window() {
    assert!(!pad_heard(true, true, false), "a pad drove an online window behind another");
    assert!(pad_heard(true, true, true));
    assert!(pad_heard(false, true, false), "the keyboard only reaches the focused window anyway");
    assert!(pad_heard(true, false, false), "offline menus keep taking a pad in the background");
}

#[test]
fn an_online_match_comes_back_to_its_lobby() {
    use crate::net::{Pick, Room, Seat};
    let seats = vec![Some(Seat { peer: "host".into(), pick: Pick::disc(3, 0) }), Some(Seat { peer: "g".into(), pick: Pick::disc(8, 1) })];
    let room = Room { name: "ROOM".into(), seats, names: [("host".into(), "H".into()), ("g".into(), "G".into())].into(), ..Default::default() };
    let mut kept = Menu { screen: Screen::Lobby, sel: 0, ..default() };
    (kept.net.room, kept.net.me, kept.net.status) = (Some(room.clone()), "g".into(), "Back in the lobby.".into());
    let run = |kept: Option<Menu>| {
        let mut app = App::new();
        app.insert_resource(crate::parse(std::iter::once("no-disc.iso".to_string())).args).insert_resource(Roster(Vec::new(), "no-mods".into()));
        if let Some(m) = kept {
            app.insert_resource(Kept(m));
        }
        app.add_systems(Startup, setup);
        app.update();
        app.world_mut().remove_resource::<Menu>().unwrap()
    };
    let m = run(Some(kept.clone()));
    assert_eq!(m.screen, Screen::Lobby);
    assert_eq!((m.net.room.as_ref(), m.net.me.as_str(), m.net.status.as_str()), (Some(&room), "g", "Back in the lobby."));
    assert_eq!((m.seats, m.doubles, m.bots), (kept.seats, kept.doubles, kept.bots), "no sample seats");
    // a local match's way back still lands on the home screen
    kept.screen = Screen::Confirm;
    assert_eq!(run(Some(kept)).screen, Screen::Main);
}

/// B405: the browser's and the iPhone's on-screen pads aren't counted as controllers on the home screen.
#[test]
fn touch_pad_is_no_controller() {
    let names = [Some("Touch controls (STANDARD GAMEPAD)"), Some("Touch controls (iPhone)"), Some("Xbox Controller"), None];
    assert_eq!(controllers(names.into_iter()), 2);
    assert_eq!(controllers(names[..2].iter().copied()), 0);
}

/// Writes into the store the play style and grades of characters uploaded before Browse's card went up with
/// them, as the select works them out (`read_text`), and with `HST_BAKED=<cache/previews/…-rN>` (an
/// `HST_MENU=chars HST_BAKE=all` run over the same mod folders) their costume 0's bake as the listing's picture.
/// Network, writes to the store: `HST_CARDS="<mod dir>@<PR> …"` `HST_TOKEN=<hf-token.txt>` `HST_ISO=<iso>`
/// `tools/check.sh -p hst store_cards -- --ignored`.
#[test]
#[ignore]
fn store_cards() {
    let (Ok(list), Ok(t), Ok(iso)) = (std::env::var("HST_CARDS"), std::env::var("HST_TOKEN"), std::env::var("HST_ISO")) else { return };
    let t = std::fs::read_to_string(t).unwrap();
    let token = t.trim().split_once('\n').unwrap().1.trim();
    let mut iso = Iso::open(&iso).unwrap();
    let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/MENU.BIN").unwrap());
    let grades = hst_data::exe::Menu::new(&cnf, &bin).unwrap().grades();
    let pc = iso.read("PCDATA/PCDATA.XB").unwrap();
    let pc = Archive::parse(&pc).unwrap();
    let csv = pc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("tparam.csv")).and_then(|e| pc.read(e).ok()).unwrap();
    let style = styles(&csv);
    let rt = crate::runtime();
    // one commit per pull request, not per mod: the Hub caps commits per repo
    let mut by_pr: std::collections::BTreeMap<u32, Vec<_>> = Default::default();
    for item in list.split_whitespace() {
        let (dir, pr) = item.rsplit_once('@').unwrap();
        let m = crate::mods::read_any(std::path::Path::new(dir)).unwrap();
        let row = crate::mods::tparam(&mut iso, &m).unwrap();
        let (st, g) = (mod_style(&m, &style), mod_grades(&m, &row, &csv, crate::grades::power_gain(&mut iso, &m), &grades));
        let baked = std::env::var("HST_BAKED").ok().map(|b| {
            let name = super::super::previews::dir_stamp(&m.dir);
            std::fs::read(std::path::Path::new(&b).join(format!("m-{name}-0.png"))).unwrap_or_else(|e| panic!("{}: no bake: {e}", m.id))
        });
        eprintln!("{} style {st} grades {g:?}", m.id);
        by_pr.entry(pr.parse().unwrap()).or_default().push((m.id.clone(), st as u8, g, baked));
    }
    let mut failed = 0;
    for (pr, cards) in by_pr {
        let got = rt.block_on(crate::modstore::put_cards(token, pr, cards));
        failed += got.is_err() as usize;
        eprintln!("PR #{pr}: {got:?}");
    }
    assert_eq!(failed, 0);
}

/// Upload all for mod folders, without the menus (a court or umpire mod; a character's card needs the select's
/// drawing, so upload those in the game). Network, writes to the store: `HST_UPLOAD="<mod dir> …"`
/// `HST_TOKEN=<hf-token.txt>` `HST_ISO=<iso>` `tools/check.sh -p hst store_upload -- --ignored`.
#[test]
#[ignore]
fn store_upload() {
    let (Ok(list), Ok(t), Ok(iso)) = (std::env::var("HST_UPLOAD"), std::env::var("HST_TOKEN"), std::env::var("HST_ISO")) else { return };
    let t = std::fs::read_to_string(t).unwrap();
    let (name, token) = t.trim().split_once('\n').unwrap();
    let ups: Vec<_> = list.split_whitespace().map(|d| (crate::mods::read_any(std::path::Path::new(d)).unwrap(), None, None)).collect();
    let mut left = ups.len();
    crate::modstore::publish(ups, name.trim().into(), token.trim().into(), iso);
    let mut failed = 0;
    while left > 0 {
        std::thread::sleep(std::time::Duration::from_millis(200));
        for e in crate::modstore::take() {
            if let crate::modstore::Event::Upload(dir, up) = e {
                if matches!(up, crate::modstore::Up::Queued | crate::modstore::Up::Uploading) {
                    continue;
                }
                failed += matches!(up, crate::modstore::Up::Failed(_)) as usize;
                eprintln!("{}: {up:?}", dir.display());
                left -= 1;
            }
        }
    }
    assert_eq!(failed, 0);
}

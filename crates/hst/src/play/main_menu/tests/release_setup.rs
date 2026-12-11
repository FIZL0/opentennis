//! Menu tests: the picks start that match on every release's disc. The select's players (singles, and doubles with
//! 1P's partner) and the picked court go to the match as its flags, and the match set up from each disc present
//! (`hst_data::fixture::discs`) plays those characters, partner beside 1P, on that court, by its release's rules.

use super::*;
use hst_data::exe::Release;
use hst_sim::build::Build;

/// What a match set up from `iso` with the menu's flags `a` starts with: each match player's character, the court
/// and the rules' build (match players 0 and 2 share an end; the doubles line-up's own test checks the ends).
fn started(iso: &str, a: Vec<String>) -> (Vec<i32>, u8, Build) {
    // the European disc's 60 Hz shot tables: rebuilt once, then read back from where the game keeps them beside that
    // disc (a debug build takes seconds per character to rebuild them)
    hst_sim::shot::regen::cache_in(hst_data::fixture::path(hst_data::fixture::EUROPE_ISO).with_file_name("cache/traj60"));
    let cli = crate::parse(std::iter::once(iso.to_string()).chain(a));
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
    (g.chars.clone(), g.stage, g.build)
}

/// The rules a match on `release`'s disc plays by, alone (no other release's disc lent to it): the Japanese
/// release's own; the European disc's at 60 Hz on its regenerated trajectory tables, the US rules.
fn build_of(release: Release) -> Build {
    match release {
        Release::Us | Release::Europe => Build::Us,
        Release::Japan => Build::Japan,
    }
}

/// Singles: 1P picks Ashley on the select and 2P's computer Will, on court 4 (the menu's fifth court); the match
/// starts with those players on that court, on every disc.
#[test]
fn singles_picks_start_that_match_on_every_disc() {
    let ok = press(|p| &mut p.ok);
    // singles through the select
    let mut m = Menu::default();
    m.step(Dev::Keys, ok);
    add_com(&mut m);
    m.step(Dev::Keys, press(|p| &mut p.right)); // B346: from Random onto Ashley
    assert_eq!(m.who(0), Who::Disc(0), "Ashley");
    m.step(Dev::Keys, ok);
    m.players[1].cursor = 13;
    assert_eq!(m.who(1), Who::Disc(11), "Will");
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
    m.court = 4;
    let singles = m.args(&[]);
    for disc in hst_data::fixture::discs() {
        let (iso, name) = (disc.path.to_string_lossy().into_owned(), disc.name());
        let (players, court, build) = started(&iso, singles.clone());
        assert_eq!(players, [0, 11], "{name}: singles players");
        assert_eq!((court, build), (5, build_of(disc.release)), "{name}: singles court and rules");
    }
}

/// Doubles: 1P Kaito with Big Chief as partner against Kent and Will, on court 9; the match starts with those
/// players, the partner (menu 2P) as match player 2 on 1P's team, on that court, on every disc.
#[test]
fn doubles_picks_start_that_match_on_every_disc() {
    // doubles: the select's four cards (1P, 2P on 1P's team; 3P, 4P across the net), every one a computer's but 1P's
    let mut d = Menu { screen: Screen::Confirm, doubles: true, seats: [Some(Dev::Keys), None, None, None], court: 9, umpire: 0, ..default() };
    let cards = [3, 7, 9, 11]; // Kaito, Big Chief, Kent, Will
    for (q, c) in cards.into_iter().enumerate() {
        d.players[q].cursor = GRID.iter().position(|g| g.0 == c).unwrap();
        d.players[q].random = false;
        d.players[q].ready = true;
        assert_eq!(d.who(q), Who::Disc(c));
    }
    let doubles = d.args(&[]);

    for disc in hst_data::fixture::discs() {
        let (iso, name) = (disc.path.to_string_lossy().into_owned(), disc.name());
        let (players, court, build) = started(&iso, doubles.clone());
        // menu player → match player 0, 2, 1, 3: 1P's partner is match player 2
        assert_eq!(players, [3, 9, 7, 11], "{name}: doubles players");
        assert_eq!((court, build), (10, build_of(disc.release)), "{name}: doubles court and rules");
    }
}

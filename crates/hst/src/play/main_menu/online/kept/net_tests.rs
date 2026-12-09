//! B914: a lobby kept open survives a local match: its network is held through the match's mode and given back with
//! the menu, through the game's real mode switch.

use super::super::super::Menu;
use super::super::{Go, View};
use super::{Kept, local_back};
use crate::net::{Cmd, Event, Net, Online, Relay};
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use hst_play::mode::{Mode, Next};
use std::time::Duration;

/// Built by the menu's way back.
#[derive(Resource)]
struct Back;

/// A menu with a lobby kept open (`kept`) or none.
fn menu(kept: bool) -> Menu {
    let m = Menu::default();
    let away = kept.then(|| Box::new(Kept { go: Go::Quick, seats: m.seats, p1: None, players: m.players, bots: m.bots, scroll: m.scroll, hosts: None, tour: None }));
    Menu { net: View { away, ..Default::default() }, ..m }
}

fn until(app: &mut App, done: impl Fn(&World) -> bool, what: &str) {
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        app.update();
        if done(app.world()) {
            return;
        }
    }
    panic!("never {what}");
}

pub(in crate::play::main_menu::online) fn args() -> crate::Args {
    crate::Args {
        iso: hst_data::fixture::ISO_PATH.into(),
        archives: vec![],
        shot: None,
        shot_at: 0.5,
        radius: None,
        ball: false,
        court: 0,
        stage: None,
        play: false,
        singles: true,
        chars: vec![],
        outfits: vec![],
        viewer: None,
        sound: None,
        music: false,
        umpire: 4,
        sets: 1,
        games: 4,
        pads: None,
    }
}

/// The menu (hosting a lobby on its network) → a local match → its quit → the menu, its poll run a few frames: the
/// network there, if any, and whether the menu still keeps the lobby.
fn round_trip(kept: bool) -> (Option<Net>, bool) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>();
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)));
    app.add_plugins((bevy::window::WindowPlugin { primary_window: Some(Window::default()), exit_condition: bevy::window::ExitCondition::DontExit, ..default() }, hst_play::mode::plugin));
    let on_menu = Mode::new(|app| {
        let net = Net::start(Online { relay: Relay::Off, ..Default::default() });
        net.send(Cmd::Host(Menu::default().room()));
        app.insert_resource(net);
    });
    app.world_mut().resource_mut::<Next>().0 = Some(on_menu);
    until(&mut app, |w| w.contains_resource::<Net>() && w.resource::<Next>().0.is_none(), "on the menu");
    let m = menu(kept);
    app.world_mut()
        .run_system_once(move |mut commands: Commands| {
            let again = m.clone();
            let back = local_back(&m, &mut commands, move |app| {
                app.insert_resource(Back).insert_resource(again).insert_resource(args()).add_systems(Update, super::super::poll);
            });
            let game = Mode::new(|app| _ = app.add_systems(Update, |mut exit: MessageWriter<AppExit>| _ = exit.write(AppExit::Success))).back(back);
            commands.insert_resource(Next(Some(game)));
        })
        .unwrap();
    until(&mut app, |w| w.contains_resource::<Back>() && w.resource::<Next>().0.is_none(), "back on the menu");
    (0..3).for_each(|_| app.update());
    let still = app.world().resource::<Menu>().lobby_kept();
    (app.world_mut().remove_resource::<Net>(), still)
}

#[test]
fn a_kept_lobby_keeps_its_network_through_a_local_match() {
    // nothing kept: the network goes with the menu, as before (this was the kept lobby's fate too)
    assert!(round_trip(false).0.is_none(), "a network with no lobby kept outlived the match");
    let (net, still) = round_trip(true);
    let net = net.expect("the kept lobby's network was dropped by the local match");
    // the menu's poll, back with the network, keeps the lobby (its code and seats as they were)
    assert!(still, "the menu dropped the kept lobby after the local match");
    // the same network: its lobby's events are still there to read
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        if net.poll().into_iter().any(|e| matches!(e, Event::Room(_))) {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("the network back on the menu isn't the kept lobby's");
}

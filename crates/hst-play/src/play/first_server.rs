//! Who serves first (`--first-server N`, 0-3 by match slot; 1P when not given): the match opens with that player
//! serving from the deuce court and the server rotation goes on from them (`Score::first_server`). With 1P the match
//! is the original's; the setting draws nothing from the match's generators and changes no timing.

use bevy::prelude::*;
use hst_sim::score::Score;

use super::Game;

/// The match slot that serves first.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstServer(pub u8);

impl FirstServer {
    /// The setting among a match's command line `args` (the rest are ignored).
    pub fn from_args<S: AsRef<str>>(args: &[S]) -> Self {
        let mut a = args.iter().map(AsRef::as_ref);
        let mut f = FirstServer::default();
        while let Some(x) = a.next() {
            if x == "--first-server" {
                f = FirstServer(a.next().and_then(|n| n.parse().ok()).filter(|&n: &u8| n < 4).unwrap_or(0));
            }
        }
        f
    }

    /// The `--first-server` flag for this setting, or None for 1P (the default).
    pub fn flag(self) -> Option<[String; 2]> {
        (self.0 > 0).then(|| ["--first-server".into(), self.0.to_string()])
    }
}

/// A freshly built match (`new_game`, players in place for the first serve) takes its first server. 1P leaves the
/// match as built.
pub(super) fn apply(g: &mut Game, first: Option<&FirstServer>) {
    let Some(&FirstServer(n)) = first.filter(|f| f.0 > 0) else { return };
    g.score = Score::first_server(n as i32, g.rules.players);
    super::reset_positions(g);
    g.finish.new_point(&g.score, &g.rules);
}

#[cfg(test)]
mod tests {
    use super::FirstServer;
    use crate::play::{Game, Phase};
    use bevy::prelude::*;

    #[test]
    fn offbeat_first_server_flag_round_trips() {
        assert_eq!(FirstServer::from_args(&["--play"]), FirstServer(0));
        assert_eq!(FirstServer::from_args(&["--first-server", "2", "--play"]), FirstServer(2));
        assert_eq!(FirstServer::from_args(&["--first-server", "9"]), FirstServer(0), "no such slot: 1P");
        for n in 0..4 {
            let f = FirstServer(n);
            let args: Vec<String> = f.flag().into_iter().flatten().collect();
            assert_eq!(FirstServer::from_args(&args), f);
        }
    }

    /// F32b: an online match takes the host's first server from the room, the same on every machine.
    #[test]
    fn offbeat_first_server_comes_from_the_hosts_room() {
        let room = crate::net::Room { doubles: true, seats: vec![None; 4], first_server: 2, ..Default::default() };
        for me in ["host", "g"] {
            let a = crate::play::netplay::flags(&room, me, &[], &[]);
            assert_eq!(FirstServer::from_args(&a), FirstServer(2), "{me}");
        }
        let a = crate::play::netplay::flags(&crate::net::Room { first_server: 0, ..room }, "g", &[], &[]);
        assert!(!a.contains(&"--first-server".to_string()), "1P: no flag");
    }

    /// A doubles match of computer players with 3P serving first: 3P serves the first game from where 1P would,
    /// the first serve is 3P's, and the next game goes to 4P.
    #[test]
    fn offbeat_first_server_reaches_the_match() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = set_up(FirstServer(2));
        let mut plain = set_up(FirstServer(0));
        {
            let (g, o) = (app.world().resource::<Game>(), plain.world().resource::<Game>());
            assert_eq!((g.score.server, g.score.receiver), (2, 1));
            assert_eq!(g.players[2].pos, o.players[0].pos, "3P stands where 1P serves from");
            assert_eq!(g.players[0].pos, o.players[2].pos, "and 1P at the net");
        }
        let mut servers = vec![];
        for _ in 0..12000 {
            step(&mut app);
            let g = app.world().resource::<Game>();
            if g.phase == Phase::Serve && servers.last() != Some(&g.score.server) {
                servers.push(g.score.server);
            }
            if servers.len() == 2 {
                break;
            }
        }
        assert_eq!(servers, [2, 3], "3P's game, then 4P's");
        step(&mut plain);
        assert_eq!(plain.world().resource::<Game>().score.server, 0, "no flag: 1P serves, as in the original");
    }

    fn set_up(first: FirstServer) -> App {
        use crate::play::tick_input::Replay;
        use crate::play::*;
        use crate::{Args, GameSpace};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        let iso = hst_data::fixture::ISO_PATH.into();
        app.insert_resource(Args { iso, archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: false, chars: vec![6, 1, 2, 3], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 4, pads: None });
        app.insert_resource(Pads { seats: Some([false; 4]), autoplay: false, ..default() });
        app.insert_resource(Replay(Default::default()));
        app.insert_resource(first);
        app.init_resource::<tick_input::TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_systems(Startup, setup);
        app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball).chain());
        app.update();
        app
    }

    fn step(app: &mut App) {
        use crate::play::tick_input::{IDLE, Replay};
        app.world_mut().resource_mut::<Replay>().0.push_back([IDLE; 4]);
        app.world_mut().run_schedule(FixedUpdate);
    }
}

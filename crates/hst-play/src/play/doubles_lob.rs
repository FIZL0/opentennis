//! B861: who of a doubles team goes for a lob or a death lob.

#[cfg(test)]
mod tests {
    use super::super::tick_input::{IDLE, Replay, TickPads};
    use super::super::*;
    use crate::{Args, GameSpace};
    use hst_sim::rally::step;
    use hst_sim::replay::Pad;

    const ISO: &str = hst_data::fixture::ISO_PATH;

    fn set_up(chars: Vec<usize>, court: usize, human: bool) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.insert_resource(Args { iso: ISO.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court, stage: None, play: true, singles: false, chars, outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 6, pads: None });
        app.insert_resource(Pads { seats: Some([human, false, false, false]), autoplay: false, ..default() });
        app.insert_resource(Replay(Default::default()));
        app.init_resource::<TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_systems(Startup, setup);
        app.add_systems(FixedUpdate, (remember, super::super::tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball).chain());
        app.update();
        app
    }

    /// A human player 0 that runs at the other team's ball once it is on its half and presses ○ near it.
    #[derive(Default)]
    struct Driver {
        /// Its rally shots are lobs (△).
        lobs: bool,
        pressed_for: i32,
        idle: i32,
        hold: i32,
    }

    impl Driver {
        fn pad(&mut self, g: &Game) -> Pad {
            let me = g.players[0].pos;
            let [bx, _, bz] = g.flight.ball.pos;
            let side = if me[2] > 0.0 { 1.0 } else { -1.0 };
            let coming = g.flight.ball.vel[2] * side > 0.0;
            let serving = g.phase == Phase::Serve && g.score.server == 0;
            let (tx, tz) = if serving { (me[0], me[2]) } else if coming && bz * side > 0.0 { (bx, bz) } else { (me[0], me[2]) };
            let (dx, dz) = (tx - me[0], tz - me[2]);
            let d = (dx * dx + dz * dz).sqrt();
            let (sx, sy) = if d > 0.4 { (-side * dx / d, side * dz / d) } else { (0.0, 0.0) };
            let byte = |v: f32| (128.0 + v * 127.0).clamp(0.0, 255.0) as u8;
            let mut pad = Pad { lx: byte(sx), ly: byte(sy), ..IDLE };
            self.idle += 1;
            if coming && self.pressed_for != g.shots && bz * side > 0.0 && d < 2.5 {
                (self.pressed_for, self.idle, self.hold) = (g.shots, 0, 3);
            } else if self.idle > if serving { 50 } else { 120 } {
                (self.idle, self.hold) = (0, 3);
            }
            if self.hold > 0 {
                self.hold -= 1;
                pad.buttons = if self.lobs && g.phase == Phase::Rally { Pad::TRIANGLE } else { Pad::CIRCLE };
            }
            pad
        }
    }

    /// Exploration: over a match of computers (`B861_HUMAN`: player 0 a scripted human, `B861_LOB`: who lobs), on
    /// every lob or framed hit, logs both receiving teammates each tick (`B861_TICKS`, `B861_CHARS`, `B861_COURT`).
    #[test]
    #[ignore]
    fn explore_lobs() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let n: usize = std::env::var("B861_TICKS").map_or(20000, |s| s.parse().unwrap());
        let human = std::env::var("B861_HUMAN").is_ok();
        let chars = std::env::var("B861_CHARS").map_or(vec![6, 1, 2, 3], |s| s.split(',').map(|c| c.parse().unwrap()).collect());
        let court = std::env::var("B861_COURT").map_or(0, |s| s.parse().unwrap());
        let mut app = set_up(chars, court, human);
        let mut drive = Driver { lobs: std::env::var("B861_LOB").is_ok(), ..default() };
        let mut shots = -1;
        let mut track: Option<(usize, bool)> = None;
        let (mut lobs, mut both_ran, mut both_pressed) = (0, 0, 0);
        let mut ran = [false; 2];
        let mut pressed = [false; 2];
        for t in 0..n {
            let pad = if human { drive.pad(app.world().resource::<Game>()) } else { IDLE };
            app.world_mut().resource_mut::<Replay>().0.push_back([pad, IDLE, IDLE, IDLE]);
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            if g.shots != shots {
                if track.take().is_some() {
                    both_ran += (ran[0] && ran[1]) as i32;
                    both_pressed += (pressed[0] && pressed[1]) as i32;
                    eprintln!("  -> ran {ran:?} pressed {pressed:?}");
                }
                shots = g.shots;
                if g.phase == Phase::Rally && let Some(s) = g.last_stroke && s.branch != branch::SERVE {
                    let framed = g.players[s.who].framed;
                    if s.lob || framed {
                        lobs += 1;
                        track = Some(((s.who & 1) ^ 1, framed));
                        (ran, pressed) = ([false; 2], [false; 2]);
                        eprintln!("t{t} shot {} by p{} lob {} framed {framed}", g.shots, s.who, s.lob);
                    }
                }
            }
            if g.phase != Phase::Rally {
                if track.take().is_some() {
                    both_ran += (ran[0] && ran[1]) as i32;
                    both_pressed += (pressed[0] && pressed[1]) as i32;
                    eprintln!("  -> (point over) ran {ran:?} pressed {pressed:?}");
                }
                continue;
            }
            if let Some((team, _)) = track {
                let mut line = format!("  t{t} ball {:6.2} {:6.2} {:6.2} |", g.flight.ball.pos[0], g.flight.ball.pos[1], g.flight.ball.pos[2]);
                for (k, i) in [team, team + 2].into_iter().enumerate() {
                    let (x, r) = g.doubles_ai.probe(i);
                    let p = &g.players[i];
                    ran[k] |= x.sub == step::RUN || x.sub == step::READY || x.sub == step::SWING;
                    pressed[k] |= p.contact.is_some() || p.pending.is_some();
                    let run = ((r.vec[0] - r.pos[0]).powi(2) + (r.vec[2] - r.pos[2]).powi(2)).sqrt();
                    line += &format!(" abs {} run {run:.2} d{}", r.stamp + r.n, x.defer as u8);
                    line += &format!(" p{i} sub {} f{} m{} n {:4} k {} st {} pos {:6.2} {:6.2} c {} |", x.sub, x.follow as u8, x.middle as u8, r.n, r.kind, super::super::foot_fx::state(g, i), p.pos[0], p.pos[2], p.contact.is_some() as u8 + 2 * p.pending.is_some() as u8);
                }
                eprintln!("{line}");
            }
        }
        eprintln!("lobs {lobs} both ran {both_ran} both pressed {both_pressed}");
    }

    /// B861: on a lob or a death lob at a doubles team of computer players only one of them goes for it, as in the
    /// original (its four-CPU recordings: on every lob one teammate runs, the other gives way and holds back; journal
    /// 2026-12-02-b861-doubles-lob). Both stay on the ball for more than the tick a find gives way on only when their
    /// shot records tie (the same contact frame, both runs 2.5 m or more: the original's give-way keeps it on both
    /// sides then; the four-computer match has two such ties). Checked with all four computers and with a human player 0
    /// lobbing at the computer team.
    #[test]
    fn doubles_lob_one_chaser() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        for (human, chars, ticks) in [(false, vec![7, 8, 9, 10], 19100), (true, vec![6, 1, 2, 3], 12000)] {
            let mut app = set_up(chars, 0, human);
            let mut drive = Driver { lobs: true, ..default() };
            let (mut shots, mut team, mut lobs, mut gave_way, mut both, mut ties) = (-1, None, 0, 0, 0, 0);
            for t in 0..ticks {
                let pad = if human { drive.pad(app.world().resource::<Game>()) } else { IDLE };
                app.world_mut().resource_mut::<Replay>().0.push_back([pad, IDLE, IDLE, IDLE]);
                app.world_mut().run_schedule(FixedUpdate);
                let g = app.world().resource::<Game>();
                if g.shots != shots {
                    shots = g.shots;
                    let lob = g.last_stroke.filter(|s| s.branch != branch::SERVE && (s.lob || g.players[s.who].framed));
                    team = lob.filter(|_| g.phase == Phase::Rally).map(|s| (s.who & 1) ^ 1);
                    lobs += team.is_some() as i32;
                    both = 0;
                }
                let Some(a) = team.filter(|_| g.phase == Phase::Rally) else { continue };
                // a human's rally routine state means nothing: only computer players count
                let on = |i: usize| {
                    if human && i == 0 {
                        return false;
                    }
                    let (x, r) = g.doubles_ai.probe(i);
                    matches!(x.sub, step::RUN | step::READY | step::SWING) && r.n >= 0
                };
                gave_way += [(a, a + 2), (a + 2, a)].iter().any(|&(i, j)| on(i) && g.doubles_ai.probe(j).0.follow) as i32;
                both = if on(a) && on(a + 2) { both + 1 } else { 0 };
                if both >= 2 {
                    let shot = |i: usize| {
                        let r = g.doubles_ai.probe(i).1;
                        (r.stamp + r.n, ((r.vec[0] - r.pos[0]).powi(2) + (r.vec[2] - r.pos[2]).powi(2)).sqrt())
                    };
                    let ((fa, ra), (fb, rb)) = (shot(a), shot(a + 2));
                    // 2.5 m or more as the routine works it out (PS2 rounding): a hair of slack for the plain sqrt here
                    ties += 1;
                    assert!(fa == fb && ra >= 2.49 && rb >= 2.49, "human {human} tick {t}: players {a} and {} both go for the lob (contact {fa} / {fb}, runs {ra} / {rb})", a + 2);
                }
            }
            eprintln!("human {human}: {lobs} lobs, {gave_way} ticks giving way, {ties} tie ticks");
            assert!(lobs >= 5 && gave_way > 0 && (human || ties > 0), "human {human}: {lobs} lobs, {gave_way} ticks giving way, {ties} tie ticks");
        }
    }
}

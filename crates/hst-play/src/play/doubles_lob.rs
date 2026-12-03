//! B861: who of a doubles team goes for a lob or a death lob.

#[cfg(test)]
mod tests {
    use super::super::tick_input::{IDLE, Replay, TickPads};
    use super::super::*;
    use crate::{Args, GameSpace};
    use hst_sim::rally::{step, Shot};
    use hst_sim::replay::Pad;

    const ISO: &str = hst_data::fixture::ISO_PATH;

    fn set_up(chars: Vec<usize>, court: usize, human: bool) -> App {
        set_up_seats(chars, court, [human, false, false, false])
    }

    fn set_up_seats(chars: Vec<usize>, court: usize, seats: [bool; 4]) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.insert_resource(Args { iso: ISO.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court, stage: None, play: true, singles: false, chars, outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 6, pads: None });
        app.insert_resource(Pads { seats: Some(seats), autoplay: false, ..default() });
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
        /// The player it drives.
        me: usize,
        /// Its rally shots are lobs (△).
        lobs: bool,
        /// B869: it stands still on every other ball coming at its team, leaving it to its partner.
        lazy: bool,
        /// B869: it presses only once it runs at the ball itself (else near its own spot counts as near the ball).
        at_ball: bool,
        pressed_for: i32,
        idle: i32,
        hold: i32,
    }

    impl Driver {
        fn pad(&mut self, g: &Game) -> Pad {
            let me = g.players[self.me].pos;
            let [bx, _, bz] = g.flight.ball.pos;
            let side = if me[2] > 0.0 { 1.0 } else { -1.0 };
            let coming = g.flight.ball.vel[2] * side > 0.0;
            let serving = g.phase == Phase::Serve && g.score.server == self.me as i32;
            let stand = self.lazy && g.shots % 4 >= 2;
            let (tx, tz) = if serving || stand { (me[0], me[2]) } else if coming && bz * side > 0.0 { (bx, bz) } else { (me[0], me[2]) };
            let (dx, dz) = (tx - me[0], tz - me[2]);
            let d = (dx * dx + dz * dz).sqrt();
            let (sx, sy) = if d > 0.4 { (-side * dx / d, side * dz / d) } else { (0.0, 0.0) };
            let byte = |v: f32| (128.0 + v * 127.0).clamp(0.0, 255.0) as u8;
            let mut pad = Pad { lx: byte(sx), ly: byte(sy), ..IDLE };
            self.idle += 1;
            let near = d < 2.5 && (!self.at_ball || (tx, tz) == (bx, bz));
            if coming && !stand && self.pressed_for != g.shots && bz * side > 0.0 && near {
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

    /// B869: the computer team's swings (players 1 and 3) play lobs, as the original's recordings forced them
    /// (B861a's `--lob`: the shot kind only, not who chases).
    fn lob_back(g: &mut Game) {
        for i in [1, 3] {
            let p = &mut g.players[i];
            if p.contact.is_some() || p.pending.is_some() {
                p.kind = kind::LOB;
            }
        }
    }

    /// B869: a keep, computer player 2 staying on a lob against human partner 0's valid shot record: its own run and
    /// the human's (m), and both players' z.
    #[derive(Debug, Clone, Copy)]
    struct Keep {
        run: f32,
        human_run: f32,
        z: f32,
        human_z: f32,
    }

    impl Keep {
        /// The partner spec's first rule beside a human: its run under 2.5 m and over 1 m nearer the net.
        fn nearer_net(&self) -> bool {
            self.run < 2.5 && self.z.abs() + 1.0 < self.human_z.abs()
        }
    }

    /// B869: one lob at the human + computer team.
    #[derive(Debug, Default)]
    struct HumanTeamLob {
        tick: usize,
        /// Ticks the computer player gave way to the human's valid shot record.
        gave_way: i32,
        /// The longest run of ticks both were locked on (the human's record valid, the computer running at it).
        both: i32,
        keeps: Vec<Keep>,
        /// Who hit the ball next (none: the point ended).
        next: Option<usize>,
    }

    /// B869: a doubles match of human player 0 (`Driver`, standing on every other ball) beside computer player 2,
    /// against computer players 1 and 3 whose rally shots are all lobs, over `ticks`: each lob at team 0.
    fn human_team_lobs(chars: Vec<usize>, court: usize, ticks: usize, verbose: bool) -> Vec<HumanTeamLob> {
        let mut app = set_up_seats(chars, court, [true, false, false, false]);
        let mut drive = Driver { lazy: true, at_ball: true, ..default() };
        let run = |r: &Shot| ((r.vec[0] - r.pos[0]).powi(2) + (r.vec[2] - r.pos[2]).powi(2)).sqrt();
        let mut lobs = vec![];
        let mut cur: Option<HumanTeamLob> = None;
        let (mut shots, mut both, mut defer) = (-1, 0, false);
        for t in 0..ticks {
            let pad = drive.pad(app.world().resource::<Game>());
            app.world_mut().resource_mut::<Replay>().0.push_back([pad, IDLE, IDLE, IDLE]);
            lob_back(&mut app.world_mut().resource_mut::<Game>());
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            if g.shots != shots || (cur.is_some() && g.phase != Phase::Rally) {
                if let Some(mut l) = cur.take() {
                    l.next = g.last_stroke.filter(|_| g.phase == Phase::Rally && g.shots != shots).map(|s| s.who);
                    lobs.push(l);
                }
                shots = g.shots;
                let lob = g.last_stroke.filter(|s| s.branch != branch::SERVE && s.who & 1 == 1 && (s.lob || g.players[s.who].framed));
                cur = lob.filter(|_| g.phase == Phase::Rally).map(|_| HumanTeamLob { tick: t, ..default() });
                (both, defer) = (0, false);
            }
            let Some(l) = cur.as_mut() else { continue };
            let (_, h) = g.doubles_ai.probe(0);
            let (x, r) = g.doubles_ai.probe(2);
            let valid = h.n >= 0;
            let on = matches!(x.sub, step::RUN | step::READY | step::SWING) && r.n >= 0;
            l.gave_way += (valid && x.follow) as i32;
            both = if valid && on { both + 1 } else { 0 };
            l.both = l.both.max(both);
            if x.defer && !defer && valid {
                l.keeps.push(Keep { run: run(&r), human_run: run(&h), z: g.players[2].pos[2], human_z: g.players[0].pos[2] });
            }
            defer = x.defer;
            if verbose {
                eprintln!(
                    "  t{t} human n {} abs {} run {:.2} z {:.2} | cpu sub {} f{} d{} n {} abs {} run {:.2} z {:.2}",
                    h.n, h.stamp + h.n, run(&h), g.players[0].pos[2], x.sub, x.follow as u8, x.defer as u8, r.n, r.stamp + r.n, run(&r), g.players[2].pos[2],
                );
            }
        }
        lobs
    }

    /// B869 exploration: `human_team_lobs` over one match (`B869_TICKS`, `B869_CHARS`, `B869_COURT`; `B869_VERBOSE`
    /// logs every tick).
    #[test]
    #[ignore]
    fn explore_human_team_lobs() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let n: usize = std::env::var("B869_TICKS").map_or(20000, |s| s.parse().unwrap());
        let chars = std::env::var("B869_CHARS").map_or(vec![6, 1, 2, 3], |s| s.split(',').map(|c| c.parse().unwrap()).collect());
        let court = std::env::var("B869_COURT").map_or(0, |s| s.parse().unwrap());
        for l in human_team_lobs(chars, court, n, std::env::var("B869_VERBOSE").is_ok()) {
            eprintln!("{l:.2?}");
        }
    }

    /// B869: a lob at a human + computer team. The computer partner gives way to a human whose shot record is in
    /// reach (run under 2 m), except when it is over 1 m nearer the net with a run under 2.5 m: then both lock on
    /// and the computer hits first (seen twice in the original, journal 2026-12-02-b861-doubles-lob
    /// 2-B861A-HUMAN-CPU). Its other keeps (the human's run 2 m or more) follow the partner spec's later rules.
    #[test]
    fn doubles_lob_human_team() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let (mut lobs, mut gave_way, mut nearer, mut in_reach) = (0, 0, 0, 0);
        for (chars, court, ticks) in [(vec![1, 6, 3, 2], 1, 10000), (vec![3, 2, 1, 6], 3, 10000)] {
            for l in human_team_lobs(chars.clone(), court, ticks, false) {
                lobs += 1;
                gave_way += (l.gave_way > 0) as i32;
                for k in &l.keeps {
                    let at = format!("chars {chars:?} court {court} lob at tick {}: {k:.2?}", l.tick);
                    if k.nearer_net() {
                        nearer += 1;
                        in_reach += (k.human_run < 2.0) as i32;
                        assert!(l.both >= 2 && l.next == Some(2), "{at}: both lock on ({} ticks) and the computer hits first ({:?})", l.both, l.next);
                    } else {
                        assert!(k.human_run >= 2.0, "{at}: keeps the ball from a human in reach");
                    }
                }
            }
        }
        eprintln!("{lobs} lobs, {gave_way} with the computer giving way, {nearer} nearer the net ({in_reach} with the human in reach)");
        assert!(lobs >= 20 && gave_way > 0 && nearer >= 2 && in_reach >= 1, "{lobs} lobs, {gave_way} giving way, {nearer} nearer the net, {in_reach} in reach");
    }
}

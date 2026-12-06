//! B12: the yellow smash marker belongs to the shot being struck, never the one after it. B507: the original
//! searches only for the humans on the receiving team, so a human's own lobs never show it; ours (user 2026-10-16)
//! marks every lob: one onto a team without humans is searched for its players instead, and a lob that peaks below
//! a smash top is searched with the heights capped at its peak. Presentation only: the match never reads the yellow
//! marker, and any other shot is searched as the original.

use hst_sim::sound;

use super::{COURTS, Game, PATH_MAX};

/// Whose smash `[top, middle]` heights a strike by `who` searches the yellow marker's point with: the receiving
/// team's humans (the original). A `lob` is searched for the receiving team's players when none is human, and with
/// the heights capped at its own predicted peak, so it always places a point (both ours). Each candidate names its
/// player only when the original searches it too (a human, its heights left as they are: a capped top is one the
/// uncapped ball never reaches), so only the original's points count for the gallery's "This is it!" ([`watch`]).
pub(super) fn receivers(g: &Game, who: usize, lob: bool) -> Vec<([f32; 2], Option<usize>)> {
    let theirs = || (0..g.players.len()).filter(|&i| i & 1 != who & 1);
    let humans: Vec<_> = theirs().filter(|&i| g.humans.get(i) == Some(&true)).map(|i| (g.smash_heights[i], Some(i))).collect();
    if !lob {
        return humans;
    }
    let all = if humans.is_empty() { theirs().map(|i| (g.smash_heights[i], None)).collect() } else { humans };
    // the predicted flight's peak before its first bounce (y down)
    let (mut f, mut peak) = (g.flight, -g.flight.ball.pos[1]);
    for _ in 0..PATH_MAX {
        f.step(&g.shot, &COURTS[g.court]);
        if f.bounces > 0 {
            break;
        }
        peak = peak.max(-f.ball.pos[1]);
    }
    all.into_iter()
        .map(|([t, m], i)| {
            let capped = [t.min(peak), m.min(peak)];
            (capped, i.filter(|_| capped == [t, m]))
        })
        .collect()
}

/// B678: what the gallery's manager sees of the rally this tick: the hit count, whether anyone has hit, and whether
/// a player stands within 3 m of a yellow-marker point the original placed for them.
pub(super) fn watch(g: &Game) -> sound::Watch {
    let points = g.marks.smash.iter().flat_map(|(s, ..)| s.marks.iter().zip(&s.whose)).filter_map(|(&at, &who)| Some((at, who?)));
    let at: Vec<[f32; 3]> = g.players.iter().map(|p| p.pos).collect();
    sound::Watch { hits: g.shots, hitter: g.last_hitter >= 0, near: sound::Watch::near(points, &at) }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use crate::{Args, GameSpace};
    use hst_sim::shot::{class, kind};

    const ISO: &str = hst_data::fixture::ISO_PATH;

    /// A singles match (chars 6, 1, court 0) with these seats human, the rest bots; set up, not ticked yet.
    fn bot_match(seats: [bool; 4]) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.init_asset::<crate::gs::GsMaterial>();
        app.insert_resource(Args { iso: ISO.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 6, pads: None });
        app.insert_resource(Pads { seats: Some(seats), autoplay: false, ..default() });
        app.init_resource::<tick_input::TickPads>();
        app.init_resource::<instant_replay::Recorder>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_plugins((cutaway::plugin, bodyhit::plugin, surprise::plugin, reaction_voices::plugin, match_stats::plugin, panel::plugin, popups::plugin, npcs::plugin, weather::plugin, heard::plugin));
        app.add_systems(PostStartup, setup);
        app.add_systems(FixedUpdate, (remember, effects::tick, tick_input::systems(), control, simulate, start_effects, age_balloons, motions, character::tick, played_out, held_ball, instant_replay::run).chain());
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(Startup);
        app.world_mut().run_schedule(PostStartup);
        app
    }

    /// A bot match: at every strike, the search `strike` sets up for the receiver (as if human) over the ball's own
    /// flight places a point for each lob (ground stroke or volley) and for no other shot (B12's report: a lob's
    /// marker on the next hit).
    #[test]
    fn lob_places_its_own_marker() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = bot_match([false; 4]);
        let (mut shots, mut lobs) = (0, 0);
        // until two lobs (the bots' rallies decide when they come), at most 6 minutes of play
        for _ in 0..60 * 60 * 6 {
            if lobs >= 2 {
                break;
            }
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            if g.shots == shots || g.shots < 2 {
                shots = g.shots;
                continue;
            }
            shots = g.shots;
            // the path as `strike` and `smash_frame` grow it, up to the first bounce
            let mut f = g.flight;
            let mut path = vec![path_entry(&f)];
            while path.last().unwrap().bounces < 1 && path.len() < PATH_MAX {
                f.step(&g.shot, &COURTS[g.court]);
                path.push(path_entry(&f));
            }
            let mut s = SmashSearch::new(&[g.smash_heights[(g.last_hitter as usize + 1) & 1]]);
            s.search(&path);
            // a volley's lob too (the bots' rallies reach one)
            let lob = (g.shot.class == class::STROKE || g.shot.class == class::VOLLEY) && g.shot.kind == kind::LOB;
            assert_eq!(s.at().is_some(), lob, "shot {shots} (class {}, kind {}) marker {:?}", g.shot.class, g.shot.kind, s.at());
            lobs += lob as u32;
        }
        assert!(lobs >= 2, "only {lobs} lobs");
    }

    /// B507 (the user's report: their own lobs show no yellow marker; user 2026-10-16: always draw it for lobs):
    /// 1P human, pressing only △ (and ✕ to serve), so it moves to the ball by itself and lobs; the bot opponent hits
    /// all kinds. Every lob of 1P's places the marker (for the bot) before it bounces, low ones too, no other shot of 1P's sets up
    /// a search, and every shot of the opponent's from the return on does (for 1P). The original searches only for
    /// the humans on the receiving team (checked live on slot 4 in the B507 journal); the lobs onto bots are ours.
    #[test]
    fn every_lob_shows_the_marker() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = bot_match([true, false, false, false]);
        let (mut shots, mut own, mut own_lobs, mut their_lobs) = (0, 0, 0, 0);
        // a lob in the air: whether its marker has started yet
        let mut waiting: Option<bool> = None;
        for t in 0..60 * 60 * 4 {
            if own_lobs >= 2 && waiting.is_none() {
                break;
            }
            // a fresh △ press every 8 ticks, ✕ in between (the serve's toss and hit)
            let buttons = match t % 16 {
                0..4 => 0x1000,
                8..12 => 0x2000,
                _ => 0,
            };
            let pad = hst_sim::replay::Pad { buttons, ..tick_input::IDLE };
            app.insert_resource(tick_input::Replay([[pad, tick_input::IDLE, tick_input::IDLE, tick_input::IDLE]].into()));
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            if let Some(started) = &mut waiting {
                *started |= g.marks.start;
                if g.flight.bounces > 0 || g.shots != shots {
                    assert!(*started, "shot {shots}: a lob bounced without a marker");
                    waiting = None;
                }
            }
            if g.shots == shots || g.shots < 2 {
                shots = g.shots;
                continue;
            }
            shots = g.shots;
            let lob = g.shot.class == class::STROKE && g.shot.kind == kind::LOB;
            if g.last_hitter == 0 {
                assert_eq!(g.marks.smash.is_some(), lob, "shot {shots}: 1P's shot (lob {lob}) and its smash search");
                own += 1;
                own_lobs += lob as u32;
            } else {
                assert!(g.marks.smash.is_some(), "shot {shots}: no smash search for the human receiver");
                their_lobs += lob as u32;
            }
            if lob {
                waiting = Some(g.marks.start);
            }
        }
        // the bot rarely lobs back at a lobber (`lob_places_its_own_marker` covers the opponent's lobs)
        assert!(own_lobs >= 2, "1P: {own} shots, {own_lobs} lobs; the opponent's lobs: {their_lobs}");
    }

    /// B943 (the user's report: a lob hit after a fault whistles on, repeating and oddly pitched): a fault's receiver
    /// may still strike the ball after the call (B69), and a lob's whistle stops only at its bounce, so one still in
    /// the air when the next serve is set up sounded on (re-pitched by the ball in the server's hand) until the next
    /// hit. The bots' first fault, then a lob by the receiver during the call (as B69's test): its whistle starts
    /// once, and nothing sounds from the second serve's set-up until that serve's hit.
    #[test]
    fn lob_after_a_fault_whistles_once() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = bot_match([false; 4]);
        for _ in 0..60 * 60 * 10 {
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            if g.phase == Phase::Post && g.rally.faults == 1 {
                break;
            }
        }
        let g = &mut *app.world_mut().resource_mut::<Game>();
        assert_eq!((g.phase.clone(), g.rally.faults), (Phase::Post, 1), "no fault");
        let (receiver, server) = (g.score.receiver as usize, g.score.server as usize);
        let started = g.whistle.1;
        let at = g.players[server].pos;
        strike(g, receiver, class::STROKE, kind::LOB, at, (1, 0, 0));
        assert!(matches!(g.flight_sound, Some(hst_sim::sound::Flight::Whistle { .. })) && g.whistle == (true, started + 1), "the lob doesn't whistle: {:?} {:?}", g.flight_sound, g.whistle);
        let mut serve = false;
        for t in 0..60 * 10 {
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            assert!(g.whistle.1 == started + 1 || serve, "tick {t}: another whistle in the call");
            serve |= g.phase == Phase::Serve;
            // the second serve's hit (and its own flight sound, if any)
            if serve && g.shots > 0 {
                return;
            }
            assert!(!(serve && g.whistle.0), "tick {t}: the lob's whistle sounds on into the second serve (ball bounces {})", g.flight.bounces);
        }
        panic!("no second serve's hit");
    }
}

//! The reaction voices after a point (`hst_sim::sound::reaction_voice`): on the reactions' 5th frame each player
//! the post-point camera (as the last frame drew it) has in close view (`sound::reaction_view`) cheers or groans by their reaction motion. The
//! view test takes the model's origin, its pelvis as last posed, and the player's spot: its position, or for
//! character 13 the head the last cut-away it was in predicted (`cutaway::Director::head`).
//!
//! B1034, B1051: around the game's own instant replay (`instant_replay::own_replay`) the original voices a reaction
//! once, in the replay's post-point, on the instant replay's keys: its live post-point, with the replay coming, has no
//! reactions (`instant_replay::own_coming`), so nothing to voice. The replay's view test sees its post-point cut-away,
//! which has the camera from the reactions' 2nd frame, as live. A replay's start cuts the reaction lines still to key
//! on or sounding (`cut`), as the original's start keys off what sounds; B1052: every match sound, a few ticks in.

use bevy::prelude::*;
use hst_sim::sound;

use super::Game;

pub fn plugin(app: &mut App) {
    app.init_resource::<Frames>().init_resource::<Sounding>().add_systems(FixedUpdate, step.after(super::simulate).before(super::start_effects));
}

/// Frames since the reactions started.
#[derive(Resource, Default, Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Frames(u32);

pub(super) fn step(mut g: ResMut<Game>, mut frames: ResMut<Frames>, posed: Option<Res<super::bodyhit::Posed>>, bones: Option<Res<super::bodyhit::Bones>>, director: Option<Res<super::cutaway::Director>>, rules: Option<Res<crate::replay_choice::Choice>>, net: Option<Res<super::netplay::Netplay>>) {
    let frames = &mut frames.0;
    if !g.post.as_ref().is_some_and(|p| p.reacted) {
        return *frames = 0;
    }
    *frames += 1;
    if *frames != 5 || g.players.len() < 2 {
        return;
    }
    let g = &mut *g;
    // B1051: the camera the last frame was drawn with (the cut-away's, from the reactions' 2nd frame), whichever of
    // this tick's camera steps (`cutaway::step`) has run
    let v = g.prev_view;
    let [x, y, z] = v.eye;
    let eye = [x, y, z, 1.0];
    let [x, y, z] = v.rot[2];
    let look = [x, y, z, 0.0];
    let view = matrix(&v);
    let focal = 240.0 / hst_sim::musl::tanf(v.fov);
    let n = g.players.len() as u32;
    // B1034: the original reacts after a point its own replay will show only in that replay, on the replay's keys
    let own = super::instant_replay::own_replay(g, rules.as_deref(), net.is_some());
    for i in 0..g.players.len() {
        let p = &g.players[i];
        let pos = [p.pos[0], p.pos[1], p.pos[2], 1.0];
        let origin = pelvis(g, i, posed.as_deref(), bones.as_deref()).unwrap_or(pos);
        let at = spot(g.chars.get(i).copied(), pos, director.as_deref().and_then(|d| d.head(i)));
        if !sound::reaction_view(eye, look, &view, focal, origin, at) {
            continue;
        }
        // ponytail: a body-hit player standing has no reaction motion; any other motion voices alike
        let motion = p.root.map_or(-1, |r| r.motion as i32);
        let lost = i as i32 & 1 != g.post_winner & 1;
        let Some(rv) = sound::reaction_voice(n, motion, lost, own.is_some(), || g.rng.shared.r15() % 100) else { continue };
        if let Some(play) = g.voices[i].react(i, rv, || g.rng.shared.r15()) {
            g.lines.push(super::emote::Line::Reaction(i, play));
        }
    }
}

/// B1034: the reaction lines played (`emote::play_lines`), while still sounding or to key on.
#[derive(Resource, Default)]
pub(super) struct Sounding(pub Vec<u64>);

/// B1052: a replay's cut (`instant_replay::cut`), as the original's keys off what sounds a few ticks into it: every
/// match sound stops (`audio::Sound::cut_match`), the reaction lines among them, so a line voiced just before □ isn't
/// heard on into the replay, then again in its post-point.
pub(super) fn cut(w: &mut World) {
    if let Some(mut s) = w.get_resource_mut::<Sounding>() {
        s.0.clear();
    }
    if let Some(sound) = w.get_resource::<crate::audio::Sound>() {
        sound.cut_match();
    }
}

/// The view test's spot: character 13's is its head as the last cut-away it was a subject of predicted it (stale
/// on a point it isn't one), everyone else's its position.
fn spot(character: Option<i32>, pos: [f32; 4], head: Option<[f32; 4]>) -> [f32; 4] {
    // ponytail: before character 13's first cut-away the game reads whatever its memory held; the position stands in
    if character == Some(13) { head.unwrap_or(pos) } else { pos }
}

/// Player `i`'s `Bip01Pelvis` in game space as the motion player last posed it (`step` runs before this tick's
/// pose), or `None` before the first pose.
fn pelvis(g: &Game, i: usize, posed: Option<&super::bodyhit::Posed>, bones: Option<&super::bodyhit::Bones>) -> Option<[f32; 4]> {
    let data = g.data.get(i)?;
    let n = bones?.of(i, data).at[4]?;
    let w = hst_sim::pose::node_world(&data.skeleton, posed?.locals(i)?, n, &super::player_matrix(&g.players[i]));
    Some([w[3][0], w[3][1], w[3][2], 1.0])
}

/// `v`'s world → camera matrix as `vu0::transform` takes it (column k is camera axis k).
pub(super) fn matrix(v: &hst_sim::camera::View) -> [[f32; 4]; 4] {
    let mut m = [[0.0; 4]; 4];
    for (k, axis) in v.rot.iter().enumerate() {
        for (row, &a) in m.iter_mut().zip(axis) {
            row[k] = a;
        }
        m[3][k] = -axis.iter().zip(v.eye).map(|(a, e)| a * e).sum::<f32>();
    }
    m[3][3] = 1.0;
    m
}

impl super::snapshot::Wire for Frames {}

#[cfg(test)]
mod tests {
    #[test]
    fn matrix_is_local() {
        let v = hst_sim::camera::View { rot: [[0.6, 0.0, -0.8], [0.0, 1.0, 0.0], [0.8, 0.0, 0.6]], eye: [1.0, -2.0, 3.0], fov: 0.5 };
        let p = [4.0, 5.0, -6.0];
        let got = hst_sim::vu0::transform(&super::matrix(&v), [p[0], p[1], p[2], 1.0]);
        let want = v.local(p);
        assert!((0..3).all(|k| (got[k] - want[k]).abs() < 1e-5), "{got:?} {want:?}");
    }

    #[test]
    fn character_13_tests_its_predicted_head() {
        let (pos, head) = ([3.0, 0.0, -12.0, 1.0], [3.1, -1.2, -11.9, 1.0]);
        assert_eq!(super::spot(Some(13), pos, Some(head)), head);
        assert_eq!(super::spot(Some(13), pos, None), pos);
        assert_eq!(super::spot(Some(12), pos, Some(head)), pos);
    }

    /// B1034, B1052: a replay's cut stops the reaction lines and every other match sound; a sound from outside the
    /// match plays on.
    #[test]
    fn a_replay_cut_stops_the_match_sounds() {
        let sound = crate::audio::Sound::bare();
        let outside = sound.endless();
        sound.begin_match();
        let (line, other) = (sound.endless(), sound.endless());
        let mut w = bevy::prelude::World::new();
        w.insert_resource(sound.clone());
        w.insert_resource(super::Sounding(vec![line]));
        super::cut(&mut w);
        assert!(!sound.playing(line), "the reaction line plays on");
        assert!(!sound.playing(other), "another match sound plays on");
        assert!(sound.playing(outside), "a sound outside the match was cut");
        assert!(w.resource::<super::Sounding>().0.is_empty());
    }
}

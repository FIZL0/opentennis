//! The post-point cut-away (`hst_sim::cutaway`): when the players start their reactions to a point, a scripted
//! shot of the player who decided it takes over the match camera until the next point.

use bevy::prelude::*;
use hst_data::iso::Iso;
use hst_sim::cutaway::{self, CameraShot, Frames, M4, PickInput, Shot};
use hst_sim::motion::id;
use hst_sim::pose::node_world;
use hst_sim::score::Event;

use super::{Figure, Game, Phase, Player, player_matrix};
use crate::Args;
use crate::character::{CharacterData, Motion};

#[derive(Resource, Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Director {
    /// The disc's camera shots, shared: copying the director (a rollback's state save, every tick online) doesn't
    /// copy them (B958).
    pub(super) shots: std::sync::Arc<[CameraShot]>,
    lists: [Vec<u8>; 3],
    /// Each list's own counter.
    counters: [usize; 3],
    /// The side of the orbit flips on every cut-away.
    mirror: bool,
    /// The last hitter and the one before (the server and receiver before any hit).
    roles: [usize; 2],
    shot: Option<(Shot, Frames, usize)>,
    /// The serve's first tick has shown the shot.
    held: bool,
    /// Each player's head as last predicted for a cut-away (shown or other), kept until they are a subject again.
    heads: [Option<[f32; 4]>; 4],
    /// B1066: how the shot on screen was picked, to pick again on a court mod when it can't see its player.
    #[serde(default)]
    repick: Option<sight::Repick>,
    /// B1066: frames in a row the shot on screen hasn't seen its player.
    #[serde(default)]
    hidden: u32,
    /// B1066: no pick could see the player this point: the match camera stays until the next.
    #[serde(default)]
    given_up: bool,
}

impl Director {
    /// A cut-away shot is on screen.
    pub(super) fn showing(&self) -> bool {
        self.shot.is_some()
    }

    /// A cut-away shot has been stepped and holds the shared camera's view (`showing` is set a tick earlier, the tick
    /// it's picked).
    pub(super) fn on_screen(&self) -> bool {
        self.shot.as_ref().is_some_and(|s| s.0.fov != 0.0)
    }

    /// B1000: an instant replay's side (`cutaway::replay_mirror`): the side the last cut-away orbited, which the
    /// replay then turns over once, so the cut-away after it orbits the same side as the one before.
    pub(super) fn replay_side(&mut self) -> bool {
        let side = self.mirror;
        self.mirror = !side;
        side
    }

    /// The player the cut-away picked or on screen films.
    #[cfg(test)]
    pub(super) fn subject(&self) -> Option<usize> {
        self.shot.as_ref().map(|s| s.2)
    }

    /// Player `i`'s head as the last cut-away they were in predicted it (`None` before their first).
    pub(super) fn head(&self, i: usize) -> Option<[f32; 4]> {
        self.heads.get(i).copied().flatten()
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup)
        .add_systems(FixedUpdate, (step, super::replay_camera::step).chain().after(super::simulate).before(super::start_effects));
    super::replay_camera::shared_plugin(app);
}

fn setup(mut commands: Commands, args: Res<Args>) {
    let mut iso = Iso::open(&args.iso).expect("open iso");
    let (cnf, bin) = (iso.read("SYSTEM.CNF").expect("SYSTEM.CNF"), iso.read("ZZBIN/GAME.BIN").expect("GAME.BIN"));
    let game = hst_data::exe::Game::new(&cnf, &bin).expect("supported disc");
    commands.insert_resource(Director {
        shots: game.camera_shots().into(),
        lists: game.cutaway_lists(),
        counters: [0; 3],
        mirror: true,
        roles: [0, 1],
        shot: None,
        held: false,
        heads: [None; 4],
        repick: None,
        hidden: 0,
        given_up: false,
    });
    commands.insert_resource(super::replay_camera::ReplayCamera::new(game.camera_shots(), game.replay_cameras()));
}

/// Bone `name`'s world matrix with the player's motion `id` (started by the `sets`-th motion set: a mod's take) as drawn at time `t` (clamped to its length), the player
/// standing at `pos`. Drawn (B502): a mod's own clip for the motion (its reactions 0x2c..0x2f can face up to half a
/// turn from the donor's the game plays), else the gameplay clip, so a shot frames the body on screen. Online, a mod's
/// gameplay clip (B556, `CharacterData::framed`): the camera decides the match's draws (`reaction_voices`), and a peer
/// without the mod's looks draws its donor.
pub(super) fn bone(p: &Player, data: &CharacterData, id: usize, sets: u32, t: f32, pos: [f32; 4], name: &str) -> Option<M4> {
    let sk = &data.skeleton;
    let c = data.framed(id, sets)?;
    let n = sk.names.iter().position(|s| s == name)?;
    let mut m = player_matrix(p);
    m[3] = pos;
    // a mod's own reaction turned as drawn (`CharacterData::reaction_turn`): its root turned in the model's frame
    if let Some(q) = data.reaction_turn(id, c) {
        let r = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| (q * a).to_array());
        let row = |i: usize| -> [f32; 4] { std::array::from_fn(|j| r[i][0] * m[0][j] + r[i][1] * m[1][j] + r[i][2] * m[2][j]) };
        (m[0], m[1], m[2]) = (row(0), row(1), row(2));
    }
    Some(node_world(sk, &c.locals(sk, t.min(c.length)), n, &m))
}

/// The time on the clock of the clip framed for `m`: a mod's own clip runs on `Motion::drawn`, else the gameplay clock.
pub(super) fn drawn_time(data: &CharacterData, m: &Motion) -> f32 {
    if !data.frame_gameplay && data.visual.contains_key(&m.id) { m.drawn.sampled } else { m.clock.sampled }
}

/// Player `i`'s head and Spine2 as their reaction will leave them `t` frames in (as drawn: a mod's own clip starts
/// with the gameplay one and runs at its speed, so `t` frames in on either clock): a team reaction (and `gu_set`)
/// carries the player along its root path. One without a reaction (a body-hit player standing) holds `motion`, its
/// current one, where it stands.
fn predicted(g: &Game, i: usize, t: f32, motion: Option<(usize, u32)>) -> Option<(M4, M4)> {
    let (p, data) = (&g.players[i], &g.data[i]);
    let Some(r) = p.root else {
        let ((id, sets), pos) = (motion?, [p.pos[0], p.pos[1], p.pos[2], 1.0]);
        return Some((bone(p, data, id, sets, t, pos, "Bip01Head")?, bone(p, data, id, sets, t, pos, "Bip01Spine2")?));
    };
    // the take the reaction draws: set the tick it started
    let sets = motion.filter(|m| m.0 == r.motion).map_or(0, |m| m.1);
    let len = data.motions.get(&r.motion)?.length;
    let pos = match data.paths.get(&r.motion) {
        Some(path) if r.motion == id::WON_GAME as usize || r.motion >= id::TEAM as usize => {
            let [fx, _, fz, _] = p.body.face.dir;
            let rows = [[p.hand * fz, 0.0, -(p.hand * fx), 0.0], [0.0, 1.0, 0.0, 0.0], [fx, 0.0, fz, 0.0]];
            cutaway::reaction_spot(path.at(t.min(len)), r.motion, g.chars[i], rows, r.base)
        }
        _ => [p.pos[0], p.pos[1], p.pos[2], 1.0],
    };
    Some((bone(p, data, r.motion, sets, t, pos, "Bip01Head")?, bone(p, data, r.motion, sets, t, pos, "Bip01Spine2")?))
}

/// [`cutaway::pick`], but a mod (`own_reactions`) never gets the close-up (B665): the game keeps that shot, the camera
/// on the ground in front of the player looking up, for the characters whose reaction is made for it, and a mod plays
/// its own reactions. The close-up's turn goes on to the next shot that fits, as for a character without it.
///
/// B1146: nor the shots the game swaps in for its donor's own reactions: a mod is picked for as a character the game
/// makes no exception for. A donor whose lost game falls to the ground (character 6) gets the loser's shot, which looks
/// down at a player sitting on the court; a mod standing in its own reaction was framed from the knees down by it.
fn pick(lists: &[Vec<u8>; 3], counters: &mut [usize; 3], i: &PickInput, own_reactions: bool) -> u8 {
    let plain = PickInput { character: PLAIN, ..*i };
    let i = if own_reactions { &plain } else { i };
    let mut n = cutaway::pick(lists, counters, i);
    while own_reactions && n == cutaway::post::CLOSE_UP {
        n = cutaway::pick(lists, counters, i);
    }
    n
}

/// B1146: a character the post-point picks make no exception for (it has the close-up, the winner's shot on a lost
/// game, and a lost game's reaction standing), a mod's stand-in for them.
const PLAIN: i32 = 1;

pub(super) fn step(mut g: ResMut<Game>, mut d: ResMut<Director>, q: Query<(&Figure, &Motion)>, mods: Option<Res<crate::mods::MatchMod>>, seen: sight::Seen) {
    // a replay runs on its own cameras (`replay_camera`); after the match-ending one its closing shot holds. B996: a
    // replay's post-point plays its cut-away as a live one does (the original's), over the closing shot
    if g.instant.replaying && (g.phase != Phase::Post || g.score.match_over) {
        d.shot = None;
        d.given_up = false;
        return;
    }
    if g.last_hitter >= 0 && g.last_hitter as usize != d.roles[0] {
        d.roles = [g.last_hitter as usize, d.roles[0]];
    }
    let event = g.post.as_ref().filter(|p| p.reacted).and_then(|p| p.event);
    let (true, Some(event)) = (g.phase == Phase::Post, event) else {
        if g.phase == Phase::Serve && g.last_hitter < 0 {
            d.roles = [g.score.server as usize, g.score.receiver as usize];
        }
        // the game's camera takes the switch back a tick late: the serve's first tick still shows the shot
        if g.phase == Phase::Serve && !d.held && d.shot.as_ref().is_some_and(|s| s.0.fov != 0.0) {
            d.held = true;
            return show(&mut g, &mut d, &q);
        }
        if d.shot.take().is_some() {
            g.prev_view = g.cam.view; // a cut doesn't blend
        }
        d.held = false;
        d.given_up = false;
        return;
    };
    let d = &mut *d;
    if d.shot.is_none() && d.given_up {
        return;
    }
    if d.shot.is_none() {
        let game_end = matches!(event, Event::Game | Event::Set);
        let winner = |i: usize| i as i32 & 1 == g.post_winner & 1;
        let [shown, other] = cutaway::roles(d.roles, g.last_hitter, game_end, g.post_winner, g.instant.replays, |i| g.body_hit == Some(i as i32));
        // ponytail: 117 frames in, as every rally point recorded; the game adds 93 or 99 instead of 97 to its 20 under
        // two flags not traced yet
        let t = if game_end { 378.0 } else { 117.0 };
        let motion = |i: usize| q.iter().find(|(f, _)| f.0 == i).map(|(_, m)| (m.id, m.sets));
        let (Some(s), Some(o)) = (predicted(&g, shown, t, motion(shown)), predicted(&g, other, t, motion(other))) else {
            return;
        };
        for (i, h) in [(shown, &s.0), (other, &o.0)] {
            if let Some(slot) = d.heads.get_mut(i) {
                *slot = Some(h[3]);
            }
        }
        let p = &g.players[shown];
        let frames = Frames {
            corner: cutaway::corner_frame([p.pos[0], 0.0, p.pos[2], 1.0]),
            shown: [cutaway::subject_frames(&s.0, &s.1), cutaway::subject_frames(&o.0, &o.1)],
            head: cutaway::IDENTITY,
            spot: [p.pos[0], p.pos[1], p.pos[2], 1.0],
        };
        let input = PickInput {
            team: p.root.is_some_and(|r| r.motion >= id::TEAM as usize),
            game_end,
            lost: !winner(shown),
            low: frames.shown[0][2][3][1] > -0.8,
            replays: g.instant.replays,
            character: g.chars[shown],
        };
        // the match's mods, the same on every peer online (a stand-in without the looks too)
        let own = mods.as_ref().is_some_and(|m| m.get(shown).is_some());
        let n = pick(&d.lists, &mut d.counters, &input, own);
        d.repick = Some(sight::Repick::new(&input, own));
        d.mirror = !d.mirror;
        info!("cut-away shot {n:#x} on player {shown} (other {other}), mirror {}", d.mirror);
        d.shot = Some((Shot::new(&d.shots, n, d.mirror), frames, shown));
        // picked the tick the reactions start, as the game; its camera switches to it (and steps it) the next
        return;
    }
    sight::show(&mut g, d, &q, &seen);
}

/// Steps the shot and shows it.
fn show(g: &mut Game, d: &mut Director, q: &Query<(&Figure, &Motion)>) {
    let (shot, frames, shown) = d.shot.as_mut().expect("started");
    // the shown player's live head
    if let Some((_, m)) = q.iter().find(|(f, _)| f.0 == *shown) {
        let p = &g.players[*shown];
        frames.spot = [p.pos[0], p.pos[1], p.pos[2], 1.0];
        if let Some(h) = bone(p, &g.data[*shown], m.id, m.sets, drawn_time(&g.data[*shown], m), [p.pos[0], p.pos[1], p.pos[2], 1.0], "Bip01Head") {
            frames.head = cutaway::head_frame(&h, p.hand < 0.0);
        }
    }
    let first = shot.fov == 0.0;
    let f = *frames;
    shot.step(|i| f.get(i));
    g.cam.view = shot.view();
    if first {
        g.prev_view = g.cam.view; // a cut doesn't blend
    }
}

impl super::snapshot::Wire for Director {}

mod sight;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character;

    /// B502: a cut-away frames the clip drawn: a stock player's gameplay reaction as before, a mod's own reaction on its
    /// own clock (a team one here: the won/lost ones also turn, `mod_reactions_turn_like_the_donor`).
    #[test]
    fn frames_follow_the_drawn_clip() {
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let (mut a, mut b, mut c, mut d) = (Assets::default(), Assets::default(), Assets::default(), Assets::default());
        let mut data = character::load_disc(&mut iso, 6, 0, &mut a, &mut b, &mut c, &mut d).unwrap();
        let mut p = Player { hand: 1.0, ..default() };
        p.body.face.dir = [0.6, 0.0, 0.8, 0.0];
        let pos = [1.0, 0.0, 2.0, 1.0];
        let mut m = Motion::default();
        m.set(0x30, 1.0, false, None, 0);
        (m.clock.sampled, m.drawn.sampled) = (5.0, 9.0);
        let gameplay = |id: usize, t: f32| {
            let (sk, c) = (&data.skeleton, &data.motions[&id]);
            let mut w = player_matrix(&p);
            w[3] = pos;
            node_world(sk, &c.locals(sk, t.min(c.length)), sk.names.iter().position(|s| s == "Bip01Head").unwrap(), &w)
        };
        let (stock, own) = (gameplay(0x30, 5.0), gameplay(0x10, 9.0));
        assert_eq!(drawn_time(&data, &m), 5.0, "stock clock changed");
        assert_eq!(bone(&p, &data, 0x30, 0, drawn_time(&data, &m), pos, "Bip01Head").unwrap(), stock, "stock frames changed");
        data.visual.insert(0x30, data.motions[&0x10].clone());
        assert_eq!(drawn_time(&data, &m), 9.0, "not the drawn clock");
        assert_eq!(bone(&p, &data, 0x30, 0, drawn_time(&data, &m), pos, "Bip01Head").unwrap(), own, "not the drawn clip");
    }

    /// B665: a mod never gets the ground close-up, on any list; a disc character's picks are `cutaway::pick`'s.
    #[test]
    fn mods_skip_the_close_up() {
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
        let lists = hst_data::exe::Game::new(&cnf, &bin).unwrap().cutaway_lists();
        let mut seen = false;
        for (team, game_end, lost, replays) in [(false, false, false, 0), (false, true, false, 0), (false, true, true, 3), (true, false, true, 1)] {
            // character 11, whose close-up the game shows (LJ's donor)
            let i = PickInput { team, game_end, lost, low: false, replays, character: 11 };
            let (mut stock, mut plain, mut modded) = ([0; 3], [0; 3], [0; 3]);
            for _ in 0..40 {
                let n = pick(&lists, &mut stock, &i, false);
                assert_eq!(n, cutaway::pick(&lists, &mut plain, &i), "a disc character's pick changed");
                seen |= n == cutaway::post::CLOSE_UP;
                assert_ne!(pick(&lists, &mut modded, &i, true), cutaway::post::CLOSE_UP, "a mod got the close-up");
            }
        }
        assert!(seen, "the disc character never got the close-up");
    }

    /// B1146: a mod on character 6 losing a game isn't given the loser's shot the game shows over that character's fall
    /// to the ground (its own reaction stands): it's picked for as a plain character.
    #[test]
    fn mods_skip_the_donors_own_shots() {
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
        let lists = hst_data::exe::Game::new(&cnf, &bin).unwrap().cutaway_lists();
        let lost = |character| PickInput { team: false, game_end: true, lost: true, low: false, replays: 3, character };
        let (mut stock, mut modded, mut plain) = ([0; 3], [0; 3], [0; 3]);
        let (mut swapped, mut kept) = (false, false);
        for _ in 0..40 {
            swapped |= pick(&lists, &mut stock, &lost(6), false) == cutaway::post::LOSER;
            let n = pick(&lists, &mut modded, &lost(6), true);
            assert_eq!(n, pick(&lists, &mut plain, &lost(PLAIN), true), "a mod on character 6 not picked for as a plain one");
            kept |= n == cutaway::post::WINNER;
        }
        assert!(swapped && kept, "character 6 swapped {swapped}, the mod kept the winner's shot {kept}");
    }

    /// A mod's own won-point reaction (which holds its root) turns where the donor's does, so a shot made for the
    /// donor's turn (0x66, 0x68 look past the player at the other one) sees its face, not its back.
    #[test]
    fn mod_reactions_turn_like_the_donor() {
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mods/hst-mods/getagrip_pc06_mitsuzane");
        let Ok(m) = crate::mods::read(&dir) else { return eprintln!("no mods/hst-mods/getagrip_pc06_mitsuzane, skipped") };
        let (mut a, mut b, mut c, mut d) = (Assets::default(), Assets::default(), Assets::default(), Assets::default());
        let data = crate::mods::load(&mut iso, &m, 0, &mut a, &mut b, &mut c, &mut d).unwrap();
        let mut p = Player { hand: 1.0, ..default() };
        p.body.face.dir = [0.0, 0.0, 1.0, 0.0];
        let pos = [0.0, 0.0, 0.0, 1.0];
        let facing = |h: M4| [-h[2][0], -h[2][2]];
        let donor = |id: usize| {
            let (sk, c) = (&data.skeleton, &data.motions[&id]);
            let n = sk.names.iter().position(|s| s == "Bip01Head").unwrap();
            facing(node_world(sk, &c.locals(sk, 117.0f32.min(c.length)), n, &player_matrix(&p)))
        };
        for (id, turns) in [(0x2c, true), (0x2d, false)] {
            assert!(data.own(data.drawn(id).unwrap()), "{id:#x}: no own clip");
            assert_eq!(data.reaction_turn(id, data.drawn(id).unwrap()).is_some_and(|q| q.angle_between(Quat::IDENTITY) > 1.0), turns, "{id:#x}");
            let (own, don) = (facing(bone(&p, &data, id, 0, 117.0, pos, "Bip01Head").unwrap()), donor(id));
            assert!(own[0] * don[0] + own[1] * don[1] > 0.5, "{id:#x}: faces {own:?}, the donor {don:?}");
        }
        // the donor's own clip (online without the looks) never turns
        assert!(data.reaction_turn(0x2c, &data.motions[&0x2c]).is_none());
    }

    /// B1146: a mod's own reaction ends facing where the donor's does, whether it holds its root (Mitsuzane) or turns
    /// by itself (Sophie's lost game turns her round at the hips: the game-ending shot on the loser saw her back).
    #[test]
    fn mod_reactions_end_facing_like_the_donor() {
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let facing = |h: M4| [-h[2][0], -h[2][2]];
        // Sophie's lost point is left out: the donor bows its head past straight down, so its head axis points back
        for (name, ids) in [("oob_pc02_sophie", &[0x2c, 0x2e, 0x2f][..]), ("getagrip_pc06_mitsuzane", &[0x2c, 0x2d, 0x2e, 0x2f][..])] {
            let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mods/hst-mods").join(name);
            let Ok(m) = crate::mods::read(&dir) else { return eprintln!("no mods/hst-mods/{name}, skipped") };
            let (mut a, mut b, mut c, mut d) = (Assets::default(), Assets::default(), Assets::default(), Assets::default());
            let data = crate::mods::load(&mut iso, &m, 0, &mut a, &mut b, &mut c, &mut d).unwrap();
            let mut p = Player { hand: 1.0, ..default() };
            p.body.face.dir = [0.0, 0.0, 1.0, 0.0];
            let pos = [0.0, 0.0, 0.0, 1.0];
            let sk = &data.skeleton;
            let head = sk.names.iter().position(|s| s == "Bip01Head").unwrap();
            for &id in ids {
                let donor = &data.motions[&id];
                let don = facing(node_world(sk, &donor.locals(sk, donor.length), head, &player_matrix(&p)));
                // the game-ending point's predicted time, past every clip's end
                let own = facing(bone(&p, &data, id, 0, 378.0, pos, "Bip01Head").unwrap());
                let cos = (own[0] * don[0] + own[1] * don[1]) / (own[0].hypot(own[1]) * don[0].hypot(don[1]));
                assert!(cos > 0.9, "{name} {id:#x}: ends facing {own:?}, the donor {don:?}");
            }
        }
    }
}


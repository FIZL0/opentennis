//! The winners' ceremony before the result page (the original's first result state): the shown side's camera clip
//! (`AZUMA/C_EFF/EFFCT.XB0` `prize/CAM/win_99`, `lost_99` or `hand_99`), every player in its ceremony motion on its
//! mark (`AZUMA/PRIZE/ANI/WINANI.XB`, `LOSTANI.XB`), confetti for a winner, the "NARROW WIN" etc. banner (F39: ours,
//! [`super::banner_art`], laid out as `result_gameset05`'s rows) and in doubles the team's name plate (`inpane_team`), and the match-end sounds: the shown
//! character's prize voice (a bit of the sound generator), the gallery's ovation or groan and, for a winner, four
//! cheers, and the result music (`bgmm_10`, win or lose) coming in once the match-end jingle has ended. It runs for
//! the camera clip's length, then the result page opens (the music plays on);
//! the figures stay behind the result page under its own camera, circling them (B705). The sim and its generators are never touched:
//! the ending is copied in `match_over` and the voice's bit drawn from that copy.

use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use hst_data::{ani, iso::Iso, xb::Archive};
use hst_sim::pose::{Clip, q_matrix};
use hst_sim::rng::Mt;
use hst_sim::sound::{self, Gallery, Reaction};

use super::{Quad, Tex, WHITE};
use crate::audio::{Sound, SoundBank};
use crate::character::{CharacterData, Face, Rig};

/// What the match's end leaves for the ceremony (`match_over`, before the next match resets the score and reseeds
/// the sound generator): the ends as they stood, and the sound generator.
/// ponytail: a static so play.rs's `Game` keeps its fields; one match ends at a time
pub(super) static ENDING: Mutex<Option<(bool, Mt)>> = Mutex::new(None);

/// B897: the match ticks that run from the one that ended the match (it counts) before the match's clock stops for
/// the ceremony, the same on every machine and in every replay of a bug report. Before, the clock ran on until the
/// ceremony's disc read finished, so the count varied. 15 is about what a desktop ran before (the dissolve's settle,
/// its still and its few frames' wait); the picture is held from the match's end ([`super::hold`]), so none of them show.
const TAIL: u32 = 15;
/// B897: the tail's ticks run so far ([`tail`]); 0 while no match has ended.
static TAILED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// B897: the tail's count after one more match tick (`ended`: a match has ended and its ceremony hasn't begun), and
/// whether the match's clock stops after this tick.
fn tail_step(count: u32, ended: bool) -> (u32, bool) {
    if !ended {
        return (0, false);
    }
    let next = (count + 1).min(TAIL);
    (next, count < TAIL && next == TAIL)
}

/// B897: a match has just ended: its tail starts from nothing (one left behind by a match quit before its ceremony
/// doesn't carry over).
pub(super) fn start_tail() {
    TAILED.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// B897: each match tick after the match has ended counts towards [`TAIL`]; on the last, the match's clock stops
/// (as the ceremony's first tick stops it), so no more match ticks run, however long the disc read takes.
/// Only while this match has its result (as [`begin`] needs): an ending left over from a match quit before its
/// ceremony never stops the next match's clock.
pub(super) fn tail(mut fixed: ResMut<Time<Fixed>>, g: Option<Res<super::super::Game>>) {
    use std::sync::atomic::Ordering::Relaxed;
    let ended = pending() && g.is_some_and(|g| g.match_stats.result.is_some());
    let (count, stop) = tail_step(TAILED.load(Relaxed), ended);
    TAILED.store(count, Relaxed);
    if stop {
        fixed.set_timestep(std::time::Duration::from_secs(1 << 20));
    }
}

/// B897: the match has played its tail ([`tail`]), so the ceremony may begin.
fn tailed() -> bool {
    TAILED.load(std::sync::atomic::Ordering::Relaxed) >= TAIL
}

/// The players' marks: (x, y, z) for the near side, singles and doubles.
const MARK: [[f32; 3]; 2] = [[0.0, 0.0, -6.4], [0.75, 0.0, -6.4]];
/// Per character: the hand slap's file (`hand_<XX><l|r><suffix>`), and whether its lost motion's first pair is `b`.
const HAND: [(&str, &str); 14] = [
    ("00", ""), ("00", "_m"), ("00", "_b"), ("03", ""), ("00", ""), ("01", ""), ("00", "_n"),
    ("02", ""), ("00", ""), ("00", "_m"), ("04", ""), ("05", "_n"), ("00", ""), ("06", ""),
];
const LOST_B: [bool; 14] = [false, false, true, false, true, true, false, true, true, false, false, true, true, false];
/// The four cheers for a winner: bearings and volume (gallery program 10 key 1).
const CHEERS: [i32; 4] = [45, 135, 225, 325];
const CHEER_VOLUME: i32 = 0x20;
/// The result music (`SND/BGM/BGMM_10.XB`, menu BGM 7) for a win and a loss alike, the tick it starts on (silent;
/// the original's loader thread got to it 44 ticks into the ceremony) and its full level, reached 55/60 a tick once
/// the match-end jingle has ended. The court BGM went with the match. Played with the match music off too (B386).
const RESULT_BGM: &str = "bgmm_10";
const BGM_AT: u32 = 44;
const BGM: f32 = 55.0;
/// B705: the camera behind the result page (seen in the original, `research/journal/2026-11-14-b705-gameset-zoom`).
/// The ceremony clip ends on a wide view; on the page's first tick the original cuts (under the page's dissolve) to
/// a camera 1 m up, 2.0575 m from the shown side's mark, looking level at it with a 70° field of view, and turns it
/// round the mark π/720 a tick (a full turn in 24 s) for as long as the page is up.
const ORBIT_HEIGHT: f32 = 1.0;
const ORBIT_RADIUS: f32 = 2.0575;
const ORBIT_FOV: f32 = 70.0;
const ORBIT_STEP: f32 = std::f32::consts::PI / 720.0;
/// The match-end jingle's play (`Sound` id), for the result music to wait on.
pub(in super::super) static END_JINGLE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Motion slots.
const WIN: usize = 0;
const HANDS: usize = 1;
const LOST: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Plan {
    /// The side the camera shows, and whether it lost (a human side beaten by the bots).
    pub shown: usize,
    pub lost: bool,
    /// Camera clip (0 win, 1 lost, 2 the doubles hand slap) and whether it is turned π about y (the far end).
    pub clip: usize,
    pub turned: bool,
    pub offset: [f32; 3],
    /// `result_gameset05` row: 0/1 annihilation, 2/3 victory/defeat, 4/5 narrow win/loss.
    pub row: usize,
    /// Each player's mark, whether it faces −z, its motion files (win, hand, lost) and the slot it starts in.
    pub marks: Vec<([f32; 3], bool)>,
    pub files: Vec<[String; 3]>,
    pub start: Vec<usize>,
    /// The voice and the gallery's reaction at once (singles, or a beaten side), not at the hand slap's end.
    pub voice_now: bool,
}

/// Which players are real on this machine: offline every human (`humans`, players on a controller); online
/// (`mine` = this machine's seats 1P..4P) only this machine's own, so a peer's side counts as the bots' would.
pub(super) fn local(humans: &[bool], mine: Option<&[usize]>) -> Vec<bool> {
    let n = humans.len();
    let seat = |i: usize| if n == 4 { [0, 2, 1, 3][i] } else { i };
    (0..n).map(|i| mine.map_or(humans[i], |m| m.contains(&seat(i)))).collect()
}

/// The ceremony for `local` (players real on this machine, [`local`]), `chars`, the `winner` side, the ends
/// `swapped` and the winner's rating (stats row 8). The shown side is the local one if exactly one side has local
/// players (win or lose, as the original's human side against the COM), else the winners.
pub(super) fn plan(local: &[bool], chars: &[i32], winner: usize, swapped: bool, rating: f32) -> Plan {
    let n = local.len();
    let doubles = n > 2;
    let mut human = [false; 2];
    for (i, &h) in local.iter().enumerate() {
        human[i & 1] |= h;
    }
    let one = human[0] != human[1];
    let shown = if one { human[1] as usize } else { winner };
    let lost = shown != winner;
    let mark = MARK[doubles as usize];
    let marks: Vec<_> = (0..n)
        .map(|i| {
            // the near side as the mark, the far one turned with z mirrored; one of each pair mirrored in x
            let far = (i & 1 == 1) != swapped;
            let mut p = mark;
            if far {
                p[2] = -p[2];
            }
            let flip = if swapped { [0, 3] } else { [2, 1] };
            if doubles && flip.contains(&i) {
                p[0] = -p[0];
            }
            (p, far)
        })
        .collect();
    let mut offset = [0.0, 0.0, marks[shown].0[2]];
    if lost {
        offset[1] = -1.3;
    } else if !one && doubles && [chars[winner], chars[winner + 2]].iter().any(|&c| c == 7 || c == 11) {
        offset[1] -= 0.4;
    }
    let files = (0..n)
        .map(|i| {
            let c = chars[i].clamp(0, 13) as usize;
            let n_ = if c == 6 || c == 11 { "_n" } else { "" };
            let (xx, suffix) = HAND[c];
            let lr = if i < 2 { 'l' } else { 'r' };
            // players 2/3 take the other pair from their partner's (0/1)
            let ab = if i < 2 { LOST_B[c] } else { !LOST_B[chars[i & 1].clamp(0, 13) as usize] };
            let ab = if ab { 'b' } else { 'a' };
            [format!("win/win_{c:02}{n_}"), format!("hand/hand_{xx}{lr}{suffix}"), format!("lost/lost_{c:02}{ab}{n_}")]
        })
        .collect();
    let start = (0..n).map(|i| if i & 1 != winner { LOST } else if doubles { HANDS } else { WIN }).collect();
    let base = if rating < 65.0 { 4 } else if rating < 80.0 { 2 } else { 0 };
    Plan {
        shown,
        lost,
        clip: if lost { 1 } else if doubles { 2 } else { 0 },
        turned: (shown == 0) == swapped,
        offset,
        row: base + lost as usize,
        marks,
        files,
        start,
        voice_now: lost || !doubles,
    }
}

/// The banner and, in doubles, the shown team's name plate (640×448).
pub(super) fn quads(plan: &Plan, doubles: bool) -> Vec<Quad> {
    let q = |tex, src: [i32; 4], dst: [i32; 4], rgb| Quad { tex, src: src.map(|c| c as f32), dst: dst.map(|c| c as f32), rgb, alpha: 128.0 };
    // F39: our crisp row, or the disc's with `--original`; F52: or a texture pack's
    let row = if super::banner_art::rows_ours() { q(Tex::Own(super::banner_art::ROW + plan.row as u8), [0, 0, 256, 80], [192, 360, 256, 80], WHITE) } else { q(Tex::Gameset, [0, plan.row as i32 * 80, 256, 80], [192, 360, 256, 80], WHITE) };
    let mut out = vec![row];
    if doubles {
        let tint = if plan.shown == 0 { [127.0, 77.0, 77.0] } else { [67.0, 101.0, 127.0] };
        for (i, rgb) in [[15.0; 3], WHITE, tint].into_iter().enumerate() {
            for (src, dst) in crate::play::pill::pill_pieces(i, [240.0, 335.0, 160.0, 32.0]) {
                out.push(Quad { tex: Tex::Pill, src, dst, rgb, alpha: 128.0 });
            }
        }
        out.push(q(Tex::Team, [0, if plan.shown == 0 { 0 } else { 32 }, 96, 32], [272, 335, 96, 32], WHITE));
    }
    out
}

/// One confetti piece, in the camera's frame (Bevy axes: x right, y up, −z ahead).
struct Flake {
    at: Vec3,
    axis: Vec3,
    spin: f32,
    phase: f32,
    /// Its colour (linear RGBA), the mesh's vertex colour.
    rgba: [f32; 4],
}

/// The confetti's box around the point 2.4 ahead of the camera, its fall and sway per tick, its count and size.
const BOX: Vec3 = Vec3::new(1.7, 1.7, 1.5);
const AHEAD: f32 = 2.4;
const FALL: f32 = 0.015;
const SWAY: f32 = 0.02;
const FLAKES: usize = 400;
const FLAKE: f32 = 0.025;

#[derive(Resource)]
pub(super) struct Ceremony {
    pub plan: Plan,
    /// Ticks run, and the camera clip's length (frames).
    pub t: u32,
    length: u32,
    /// The camera clip's keys, one per frame: rotation, position, full field of view.
    cam: Vec<([f32; 4], [f32; 4], f32)>,
    /// Per player: its three motions (bound to its skeleton), the slot playing and the time in it.
    clips: Vec<[Option<Clip>; 3]>,
    /// Per player: each motion's face (`.MOR` morphs, `.UVA` eyes), bound to its rig.
    faces: Vec<[Option<Face>; 3]>,
    /// Per player: each motion's free racket (`Racket02`, [`free_racket`]) and the joint it hangs from.
    rackets: Vec<[Option<(Clip, Option<usize>)>; 3]>,
    slot: Vec<(usize, f32)>,
    gallery: Gallery,
    court_rng: Mt,
    voice: Option<Arc<SoundBank>>,
    /// The prize voice's win program (lost is the next): 0 on the disc's prize bank, 9 (set cheer) on a mod's own bank.
    voice_program: u8,
    /// The shown character, whose prize voice speaks.
    speaker: i32,
    /// The result music (with or without `--music`) and its level.
    music: Option<(Arc<SoundBank>, Vec<u8>)>,
    level: f32,
    flakes: Vec<Flake>,
    /// B756: every flake is a quad of one mesh with one material ([`confetti_mesh`]): one draw, not one each.
    confetti: Option<(Entity, Handle<Mesh>)>,
    flake_rng: u32,
}

impl Ceremony {
    pub fn running(&self) -> bool {
        self.t < self.length
    }

    /// The camera at tick `t`, the clip's frame `t` (game space): eye, rows (right, down, forward), full FOV. Once the clip has
    /// ended and the result page is open, the page's own camera.
    fn view_at(&self, t: u32) -> ([f32; 3], [[f32; 3]; 3], f32) {
        if t > self.length {
            return orbit(&self.plan, (t - self.length - 1) as f32);
        }
        let (q, p, fov) = self.cam[(t as usize).min(self.cam.len() - 1)];
        let m = q_matrix(q);
        let turn = |r: [f32; 3]| if self.plan.turned { [-r[0], r[1], -r[2]] } else { r };
        let rows = [0, 1, 2].map(|k| turn([m[k][0], m[k][1], m[k][2]]));
        let p = turn([p[0], p[1], p[2]]);
        let o = self.plan.offset;
        ([p[0] + o[0], p[1] + o[1], p[2] + o[2]], rows, fov)
    }

    fn cosmetic(&mut self) -> f32 {
        // ponytail: a xorshift of its own for the confetti (the game's comes from its global rand)
        let mut x = self.flake_rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.flake_rng = x;
        x as f32 / u32::MAX as f32
    }
}

/// B903: the time since tick `t` (in ticks) after a frame of `dt` seconds, from `clock` (the last tick seen and the
/// time since it). The ceremony ticks at 60 Hz off its own accumulator (the match's fixed clock is stopped), so this
/// keeps one alongside it: whether the ticks of this frame ran before or after, `t` + the result is the same moment.
/// A new ceremony (`t` back below the last seen) starts from its tick.
fn between(clock: &mut (u32, f32), t: u32, dt: f32) -> f32 {
    if t < clock.0 {
        *clock = (t, 0.0);
    }
    let since = clock.1 + dt * 60.0 - (t - clock.0) as f32;
    // up to 2: read before this frame's tick ran, a tick is due and the moment is past t + 1; no further while no tick
    // comes (the clip's end held under its dissolve)
    *clock = (t, since.clamp(0.0, 2.0));
    clock.1
}

impl Ceremony {
    /// B903: the camera `s` ticks after tick `t`, between the two whole ticks around it: eye and FOV lerped, the rows
    /// slerped. Never across the cut from the clip's last frame to the result page's camera (held on the last frame).
    fn view_between(&self, s: f32) -> ([f32; 3], [[f32; 3]; 3], f32) {
        let mut at = self.t as f32 + s.max(0.0);
        if self.t <= self.length {
            at = at.min(self.length as f32);
        }
        let (t, s) = (at.floor() as u32, at.fract());
        let a = self.view_at(t);
        if s <= 0.0 {
            return a;
        }
        let b = self.view_at(t + 1);
        let rot = |r: [[f32; 3]; 3]| Quat::from_mat3(&Mat3::from_cols(r[0].into(), r[1].into(), r[2].into()));
        let m = Mat3::from_quat(rot(a.1).slerp(rot(b.1), s));
        let eye = Vec3::from(a.0).lerp(b.0.into(), s).to_array();
        (eye, [m.x_axis.to_array(), m.y_axis.to_array(), m.z_axis.to_array()], a.2 + (b.2 - a.2) * s)
    }
}

/// The result page's camera `k` ticks after it opened: level with the shown side's mark at [`ORBIT_HEIGHT`],
/// [`ORBIT_RADIUS`] from it, starting on the ceremony camera's side and circling it [`ORBIT_STEP`] a tick.
fn orbit(plan: &Plan, k: f32) -> ([f32; 3], [[f32; 3]; 3], f32) {
    let a = -k * ORBIT_STEP;
    let turn = |r: [f32; 3]| if plan.turned { [-r[0], r[1], -r[2]] } else { r };
    let out = turn([a.sin(), 0.0, a.cos()]);
    let o = plan.offset;
    let eye = [o[0] + ORBIT_RADIUS * out[0], -ORBIT_HEIGHT, o[2] + ORBIT_RADIUS * out[2]];
    let forward = [-out[0], 0.0, -out[2]];
    let down = [0.0, 1.0, 0.0];
    let right = [down[1] * forward[2], 0.0, -down[1] * forward[0]];
    (eye, [right, down, forward], ORBIT_FOV.to_radians())
}

#[derive(Component)]
pub(super) struct Confetti;

/// A match has ended and its ceremony hasn't begun (`HST_STATS_PAGE=1` skips it).
pub(super) fn pending() -> bool {
    ENDING.lock().unwrap().is_some() && !std::env::var("HST_STATS_PAGE").is_ok_and(|p| p == "1")
}

/// What the ceremony takes from the disc: the camera clip's keys, each player's motions, faces and free rackets, the
/// prize voice (and its win program) and the result music.
pub(super) struct Disc {
    cam: Vec<([f32; 4], [f32; 4], f32)>,
    clips: Vec<[Option<Clip>; 3]>,
    faces: Vec<[Option<Face>; 3]>,
    rackets: Vec<[Option<(Clip, Option<usize>)>; 3]>,
    voice: Option<Arc<SoundBank>>,
    voice_program: u8,
    music: Option<(Arc<SoundBank>, Vec<u8>)>,
}

/// Reads [`Disc`] for `plan`: `data` the players' characters, `speaker` the shown one's disc character, `court` the
/// stage, `modded` the shown player's mod character if it speaks for itself.
fn read(iso: &str, plan: &Plan, data: &[Arc<CharacterData>], speaker: i32, court: u8, modded: Option<&crate::mods::Mod>) -> Disc {
    let mut iso = Iso::open(iso).expect("open iso");
    let cam_name = ["win_99", "lost_99", "hand_99"][plan.clip];
    let effct = iso.read("AZUMA/C_EFF/EFFCT.XB0").expect("EFFCT on disc");
    let arc = Archive::parse(&effct).expect("xb archive");
    let e = arc.entries.iter().find(|e| e.name.replace('\\', "/").ends_with(&format!("prize/CAM/{cam_name}.CAM"))).expect("ceremony camera");
    let (cam, fov) = ani::parse_cam(&arc.read(e).expect("archive bytes")).expect("camera clip");
    let keys = |l: &Vec<(i32, [f32; 4])>| l.iter().map(|k| k.1).collect::<Vec<_>>();
    let (rot, pos, fov) = (keys(&cam.tracks[0].rotation), keys(&cam.tracks[0].position), keys(&fov.tracks[0].position));
    let cam = (0..rot.len()).map(|k| (rot[k], pos[k], fov[k][0])).collect();
    let raw: Vec<Vec<u8>> = ["AZUMA/PRIZE/ANI/WINANI.XB", "AZUMA/PRIZE/ANI/LOSTANI.XB"].iter().filter_map(|p| iso.read(p).ok()).collect();
    let archives: Vec<Archive> = raw.iter().filter_map(|d| Archive::parse(d).ok()).collect();
    let file = |name: &str, ext: &str| {
        let tail = format!("pcani/{}.{ext}", name.to_ascii_lowercase());
        archives.iter().find_map(|a| a.read(a.entries.iter().find(|e| e.name.replace('\\', "/").to_ascii_lowercase().ends_with(&tail))?).ok())
    };
    let motion = |name: &str| ani::parse(&file(name, "ani2")?).ok();
    let n = data.len();
    let rackets = (0..n).map(|i| std::array::from_fn(|s| motion(&plan.files[i][s]).and_then(|a| free_racket(&data[i], &a)))).collect();
    // ponytail: a mod character beyond the 14 plays stock character 13's files on its own skeleton
    let clips = (0..n).map(|i| std::array::from_fn(|s| motion(&plan.files[i][s]).map(|a| Clip::new(&data[i].skeleton, &a)))).collect();
    let faces = (0..n)
        .map(|i| {
            let d = &data[i];
            std::array::from_fn(|s| crate::character::face(file(&plan.files[i][s], "mor"), file(&plan.files[i][s], "uva"), &d.skeleton, &|t| d.morph_target(t)))
        })
        .collect();
    let b = if court == 7 { "B" } else { "" };
    // B181: a mod character (not a costume pack) never speaks its donor's; it has no prize take, so it says its own
    // set cheer / groan (programs 9 / 10)
    let (voice, voice_program) = match modded {
        Some(m) => (crate::mods::voice(m), 9),
        None => (SoundBank::load(&mut iso, &format!("SND/VOICE/PRIZE/PC_HV{speaker:02}{b}.XB0"), &format!("data/sound/VOICE/PRIZE/sgv_vc{speaker:02}f{}.hd", b.to_lowercase())), 0),
    };
    // B386: the result music plays whatever the match music setting (that is the court's BGM only)
    let music = SoundBank::music(&mut iso, "Menu", RESULT_BGM).map(|(b, m)| (Arc::new(b), m));
    Disc { cam, clips, faces, rackets, voice: voice.map(Arc::new), voice_program, music }
}

/// B760: the ceremony being read: its plan, and the disc's part on its way (off the frame, [`crate::jobs`]) or here.
pub(super) enum Reading {
    Job(crate::jobs::Job<Disc>),
    Done(Disc),
}

/// Builds the ceremony when the match has ended: the plan, the clips, the voice bank, the confetti. The disc is read
/// off the frame while the still of the match's last frame is on its way, and the ceremony begins once both are here.
#[allow(clippy::too_many_arguments)]
pub(super) fn begin(
    mut commands: Commands,
    args: Res<crate::Args>,
    g: Res<super::super::Game>,
    screen: Res<super::Screen>,
    cer: Option<Res<Ceremony>>,
    mut dissolve: ResMut<super::dissolve::Dissolve>,
    art: Option<Res<super::Art>>,
    camera: Query<Entity, With<crate::Orbit>>,
    net: Option<Res<super::super::netplay::Netplay>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    match_mod: Option<Res<crate::mods::MatchMod>>,
    look: Option<Res<ConfettiLook>>,
    mut reading: Local<Option<(Plan, Reading)>>,
) {
    let table = g.match_stats.result.as_ref().filter(|_| !screen.open && cer.is_none() && pending());
    let Some(table) = table else {
        *reading = None;
        return;
    };
    let c = |plan: &Plan| g.chars[plan.shown].clamp(0, 13);
    if reading.is_none() {
        let Some(swapped) = ENDING.lock().unwrap().as_ref().map(|e| e.0) else { return };
        let n = g.players.len();
        let humans: Vec<bool> = (0..n).map(|i| g.humans.get(i).copied().unwrap_or(false)).collect();
        let winner = table.winner.min(1);
        let local = local(&humans, net.as_ref().map(|np| &np.lock.mine[..]));
        let mut plan = plan(&local, &g.chars, winner, swapped, table.rows[winner][8]);
        vary_lost(&mut plan, &g.chars, winner);
        let modded = match_mod.as_ref().and_then(|m| m.0.get(plan.shown)?.as_ref()).filter(|m| m.disc_voice().is_none()).cloned();
        let (iso, data, speaker, court) = (args.iso.clone(), g.data.to_vec(), c(&plan), g.stage);
        let job = crate::jobs::spawn({
            let (iso, plan, data, modded) = (iso.clone(), plan.clone(), data.clone(), modded.clone());
            move || read(&iso, &plan, &data, speaker, court, modded.as_ref())
        });
        // no pool (headless tests): read here
        let r = job.map_or_else(|| Reading::Done(read(&iso, &plan, &data, speaker, court, modded.as_ref())), Reading::Job);
        *reading = Some((plan, r));
    }
    let Some((_, r)) = reading.as_mut() else { return };
    if let Reading::Job(j) = r
        && let Some(d) = j.poll()
    {
        *r = Reading::Done(d);
    }
    // the match's last frame dissolves into the ceremony
    // B897: and not before the match has played its tail, so the ticks after match point don't depend on the read
    if !dissolve.cut(&mut commands, super::dissolve::TO_CEREMONY, matches!(r, Reading::Done(_)) && tailed()) {
        return;
    }
    let Some((plan, Reading::Done(disc))) = reading.take() else { return };
    ENDING.lock().unwrap().take();
    start_tail();
    let length = (disc.cam.len() as u32).saturating_sub(1);
    let slot = plan.start.iter().map(|&s| (s, 0.0)).collect();
    let speaker = c(&plan);
    let mut cer = Ceremony {
        plan,
        t: 0,
        length,
        cam: disc.cam,
        clips: disc.clips,
        faces: disc.faces,
        rackets: disc.rackets,
        slot,
        gallery: g.gallery.clone(),
        court_rng: g.rng.court.clone(),
        voice: disc.voice,
        voice_program: disc.voice_program,
        speaker,
        music: disc.music,
        level: 0.0,
        flakes: Vec::new(),
        confetti: None,
        flake_rng: 0x2545_f491,
    };
    if let Some(l) = &look {
        commands.entity(l.warm).try_despawn();
        // the next match warms its own (its art may differ)
        commands.remove_resource::<ConfettiLook>();
    }
    if let (false, Ok(cam), Some(art)) = (cer.plan.lost, camera.single(), art) {
        for _ in 0..FLAKES {
            let r = |c: &mut Ceremony| c.cosmetic() * 2.0 - 1.0;
            let at = Vec3::new(r(&mut cer) * BOX.x, r(&mut cer) * BOX.y, -AHEAD + r(&mut cer) * BOX.z);
            let axis = Vec3::new(r(&mut cer), r(&mut cer), r(&mut cer)).try_normalize().unwrap_or(Vec3::Y);
            let hue = cer.cosmetic() * 360.0;
            let rgba = Color::hsl(hue, 1.0, 0.6).to_linear().to_f32_array();
            let phase = r(&mut cer) * std::f32::consts::PI;
            let spin = cer.cosmetic() * std::f32::consts::TAU;
            cer.flakes.push(Flake { at, axis, spin, phase, rgba });
        }
        // B761: the look the match has drawn since its start ([`warm`]), so its pipeline is already built
        let material = look.as_ref().map_or_else(|| materials.add(confetti_material(&art)), |l| l.material.clone());
        let mesh = meshes.add(confetti_mesh(&cer.flakes));
        // the quads move every frame: no bounds to cull by, and no shadow (blended draws cast none)
        let root = commands
            .spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material), Transform::default(), Visibility::default(), Confetti, bevy::camera::visibility::NoFrustumCulling, bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver))
            .id();
        commands.entity(cam).add_child(root);
        cer.confetti = Some((root, mesh));
    }
    info!("winners' ceremony: {:?}", cer.plan.files);
    commands.insert_resource(cer);
}

/// The voice (`lost` program, either of its two lines, [`pick`]) and the gallery's ovation or groan.
fn shout(c: &mut Ceremony, sound: Option<&Sound>) {
    let bit = pick(c.speaker, 1 + c.plan.lost as u8, 2);
    info!("ceremony voice: character {} program {} line {bit}", c.speaker, c.plan.lost as u8);
    if let (Some(s), Some(v)) = (sound, &c.voice) {
        s.play_centre(v, sound::Play { slot: 1, program: c.voice_program + c.plan.lost as u8, key: bit, volume: 0x80, speed: 1.0 });
    }
    let roll = &mut || c.court_rng.next();
    c.gallery.point(Reaction { cheer: true, event: Some(if c.plan.lost { 4 } else { 3 }), chain: true }, roll);
}

/// One ceremony tick: its sounds, the motions, the confetti.
pub(super) fn tick(c: &mut Ceremony, players: u32, court: u8, sound: Option<&Sound>, gallery: Option<&Arc<SoundBank>>) {
    if c.t == 0 {
        if c.plan.voice_now {
            shout(c, sound);
        }
        if let (false, Some(s), Some(b)) = (c.plan.lost, sound, gallery) {
            for angle in CHEERS {
                s.play_toward(b, sound::Play { slot: 6, program: 10, key: 1, volume: CHEER_VOLUME, speed: 1.0 }, angle);
            }
        }
    }
    if let (Some(s), Some((bank, mid))) = (sound, &c.music) {
        if c.t == 0 {
            s.stop_music();
        }
        if c.t == BGM_AT {
            s.music(bank, mid, 0);
            info!("result music starts");
        }
        if c.t >= BGM_AT {
            let step = BGM / 60.0;
            let jingle = END_JINGLE.load(std::sync::atomic::Ordering::Relaxed);
            c.level = if jingle != 0 && s.playing(jingle) { c.level - step } else { c.level + step }.clamp(0.0, BGM);
            s.music_volume(c.level as u32);
        }
    }
    c.t += 1;
    for i in 0..c.slot.len() {
        let (s, t) = c.slot[i];
        let len = c.clips[i][s].as_ref().map_or(0.0, |c| c.length);
        let t = t + 1.0;
        c.slot[i] = match s {
            _ if t < len => (s, t),
            WIN => (WIN, 10.0),
            HANDS => {
                if i == c.plan.shown {
                    shout(c, sound);
                }
                (WIN, 0.0)
            }
            _ => (s, len),
        };
    }
    let roll = &mut || c.court_rng.next();
    for (p, angle) in c.gallery.step(court, players, false, &sound::Watch::default(), roll) {
        if let (Some(s), Some(b)) = (sound, gallery) {
            s.play_toward(b, p, angle);
        }
    }
    for f in &mut c.flakes {
        f.at.y -= FALL;
        f.phase += SWAY;
        if f.phase > std::f32::consts::PI {
            f.phase -= std::f32::consts::TAU;
        }
        f.spin += 20f32.to_radians();
        let centre = Vec3::new(0.0, 0.0, -AHEAD);
        let d = f.at - centre;
        f.at = centre + Vec3::new(wrap(d.x, BOX.x), wrap(d.y, BOX.y), wrap(d.z, BOX.z));
    }
}

/// B210 (ours, presentation): every celebration a character has on the disc takes turns — its lost motion's two
/// pairs (`lost_XXa`, `lost_XXb`) and each prize voice program's two lines; the one win motion has no other. The
/// original fixes the pair by character (`LOST_B`) and the line by a bit of the sound generator. Drawn from a
/// generator of the ceremony's own (never the sim's), never the same as the character's last of that kind.
/// ponytail: statics, one ceremony at a time; per run, not saved
static PICKS: Mutex<(u32, Vec<((i32, u8), u8)>)> = Mutex::new((0, Vec::new()));

/// Character `c`'s next pick of `kind` (0 lost pair, 1 win line, 2 lost line) among `n`, not its last one.
fn pick(c: i32, kind: u8, n: u8) -> u8 {
    let mut guard = PICKS.lock().unwrap();
    let (x, last) = &mut *guard;
    if *x == 0 {
        *x = crate::bug_record::dice() as u32 | 1;
    }
    // xorshift32
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    let prev = last.iter().find(|e| e.0 == (c, kind)).map(|e| e.1);
    let k = match prev {
        Some(p) if n > 1 => (p as u32 + 1 + *x % (n as u32 - 1)) as u8 % n,
        _ => (*x % n as u32) as u8,
    };
    last.retain(|e| e.0 != (c, kind));
    last.push(((c, kind), k));
    k
}

/// The beaten side's lost pairs taken in turn ([`pick`]): each of players 0/1 draws its own, a partner (2/3) the
/// other one, as the original pairs them.
fn vary_lost(plan: &mut Plan, chars: &[i32], winner: usize) {
    let n = chars.len();
    let loser = 1 - winner;
    let file = |c: i32, b: bool| {
        let c = c.clamp(0, 13);
        let n_ = if c == 6 || c == 11 { "_n" } else { "" };
        format!("lost/lost_{c:02}{}{n_}", if b { 'b' } else { 'a' })
    };
    if loser < n {
        let b = pick(chars[loser].clamp(0, 13), 0, 2) == 1;
        plan.files[loser][LOST] = file(chars[loser], b);
        if loser + 2 < n {
            plan.files[loser + 2][LOST] = file(chars[loser + 2], !b);
        }
    }
}

/// A ceremony motion's `Racket02`: when a motion has it the original carries the racket on that node instead of the
/// hand's `Racket` joint (Carol's and Will's air guitar, every lost motion's dropped racket). The file is flat, so
/// its parent is taken from where it sits in the depth-first order: after a hand's fingers, that hand; after the
/// legs or the camera target, the model's root.
/// ponytail: parent read from the track order (the files keep no hierarchy); the game's own binding wasn't traced
fn free_racket(d: &crate::character::CharacterData, a: &ani::Anim) -> Option<(Clip, Option<usize>)> {
    let k = a.tracks.iter().position(|t| t.name == "Racket02")?;
    let before = &a.tracks[k.checked_sub(1)?].name;
    let hand = ["Bip01LHand", "Bip01RHand"].into_iter().find(|h| before.starts_with(&h.replace("Hand", "Finger")));
    let parent = hand.and_then(|h| d.joint(h));
    // a rest offset as long as the track's own: its positions taken as they are
    let mut rest = [[0.0; 4]; 4];
    rest[3] = [a.tracks[k].length, 0.0, 0.0, 1.0];
    let sk = hst_sim::pose::Skeleton { names: vec!["Racket02".into()], parent: vec![None], rest: vec![rest] };
    Some((Clip::new(&sk, a), parent))
}

/// Whether character `c`'s ceremony files are the `_n` ones (Carol's and Will's), made for a model turned π.
fn turned_files(c: i32) -> bool {
    matches!(c.clamp(0, 13), 6 | 11)
}

/// A ceremony figure's turn and scale on its mark (`far`: the far end, turned π). A left-hander on the `_n` files
/// is mirrored in x and turned π (the original's ceremony setup, the only left-handers on the disc): a mirror in z.
/// Any other left-hander (a left-handed mod over a right-handed donor's files) is only mirrored in x, as in the
/// match: the z mirror would show its back to the camera (B367). A right-hander on `_n` files (a mod over Carol or
/// Will) takes the π turn the files are made for, unmirrored.
fn stance(far: bool, hand: f32, turned: bool) -> (Quat, Vec3) {
    let end = if far { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
    match (turned, hand < 0.0) {
        (true, true) => (end, Vec3::new(1.0, 1.0, -1.0)),
        (true, false) => (end * Quat::from_rotation_y(std::f32::consts::PI), Vec3::ONE),
        (false, true) => (end, Vec3::new(-1.0, 1.0, 1.0)),
        (false, false) => (end, Vec3::ONE),
    }
}

/// The confetti as one mesh in the camera's frame: a [`FLAKE`]-sized quad per flake at its place, sway and spin,
/// in its colour, farthest first so the blended quads draw back to front as separate draws would sort.
fn confetti_mesh(flakes: &[Flake]) -> Mesh {
    let mut order: Vec<&Flake> = flakes.iter().collect();
    order.sort_by(|a, b| a.at.z.total_cmp(&b.at.z));
    let h = FLAKE / 2.0;
    let corners = [(Vec3::new(h, h, 0.0), [1.0, 0.0]), (Vec3::new(-h, h, 0.0), [0.0, 0.0]), (Vec3::new(-h, -h, 0.0), [0.0, 1.0]), (Vec3::new(h, -h, 0.0), [1.0, 1.0])];
    let (mut pos, mut normal, mut uv, mut colour, mut index) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for f in order {
        let at = f.at + Vec3::X * f.phase.sin() * 0.1;
        let turn = Quat::from_axis_angle(f.axis, f.spin);
        let base = pos.len() as u32;
        for (c, t) in corners {
            pos.push((at + turn * c).to_array());
            normal.push((turn * Vec3::Z).to_array());
            uv.push(t);
            colour.push(f.rgba);
        }
        index.extend([0, 1, 2, 0, 2, 3].map(|k| base + k));
    }
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colour)
        .with_inserted_indices(bevy::mesh::Indices::U32(index))
}

/// The confetti's one material: the flake sheet, unlit, both faces, blended.
fn confetti_material(art: &super::Art) -> StandardMaterial {
    StandardMaterial { base_color_texture: Some(art.0[super::CONFETTI].clone()), unlit: true, cull_mode: None, alpha_mode: AlphaMode::Blend, ..default() }
}

/// B761: the confetti's material, and the one flake of it the match draws behind its camera ([`warm`]).
#[derive(Resource)]
pub(super) struct ConfettiLook {
    material: Handle<StandardMaterial>,
    warm: Entity,
}

/// B761: from the match's start, one confetti flake behind the match camera (clipped, nothing on screen) in the
/// confetti's own material and mesh layout, so the renderer builds that look's pipeline during the match and not on
/// the ceremony's first frame (on a Steam Deck that first build landed in the ceremony's opening frame). The ceremony
/// takes the material over and drops the flake.
pub(super) fn warm(
    mut commands: Commands,
    look: Option<Res<ConfettiLook>>,
    cer: Option<Res<Ceremony>>,
    art: Option<Res<super::Art>>,
    camera: Query<Entity, With<crate::Orbit>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if look.is_some() || cer.is_some() {
        return;
    }
    let (Some(art), Ok(cam)) = (art, camera.single()) else { return };
    let material = materials.add(confetti_material(&art));
    let warm = commands
        .spawn((Mesh3d(meshes.add(warm_mesh())), MeshMaterial3d(material.clone()), Transform::default(), Visibility::default(), bevy::camera::visibility::NoFrustumCulling, bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver))
        .id();
    commands.entity(cam).add_child(warm);
    commands.insert_resource(ConfettiLook { material, warm });
}

/// B864: nothing culled or hidden by the eye while the ceremony and the result page show (`crate::cull::Off`): the
/// page's camera circles the winner and swept past background meshes that popped in and out. Held from the
/// ceremony's first frame (after `begin`) while it is in the world: the page closes by ending the app, and should the
/// ceremony ever go before that, the hold goes with it and in-match culling is as before.
pub(super) fn uncull(mut commands: Commands, cer: Option<Res<Ceremony>>, mut held: Local<bool>) {
    crate::cull::hold(&mut commands, cer.is_some(), &mut held);
}

/// [`warm`]'s one flake, in camera space behind the eye (the camera looks down −z): built, never seen.
fn warm_mesh() -> Mesh {
    confetti_mesh(&[Flake { at: Vec3::new(0.0, 0.0, AHEAD), axis: Vec3::Y, spin: 0.0, phase: 0.0, rgba: [1.0; 4] }])
}

fn wrap(v: f32, half: f32) -> f32 {
    (v + half).rem_euclid(2.0 * half) - half
}

/// The ceremony's view over the match camera (game space → Bevy: (x, −y, −z)).
/// B903: drawn between ticks, so the camera glides on displays faster than 60 Hz: `clock` is (the last tick seen, the
/// time since it in ticks).
pub(super) fn show(
    cer: Option<Res<Ceremony>>,
    mut camera: Query<(&mut Transform, &mut Projection), With<crate::Orbit>>,
    window: Query<&Window>,
    time: Res<Time>,
    mut clock: Local<(u32, f32)>,
) {
    let Some(c) = cer else { return };
    let Ok((mut t, mut proj)) = camera.single_mut() else { return };
    let (eye, rows, fov) = c.view_between(between(&mut clock, c.t, time.delta_secs()));
    let b = |p: [f32; 3]| Vec3::new(p[0], -p[1], -p[2]);
    *t = Transform::from_translation(b(eye)).looking_to(b(rows[2]), -b(rows[1]));
    let aspect = window.single().map_or(4.0 / 3.0, crate::play::widescreen::scene_aspect);
    if let Projection::Perspective(p) = &mut *proj {
        p.fov = 2.0 * ((fov / 2.0).tan() * super::super::SHOWN_ASPECT.max(1.0 / aspect)).atan();
    }
}

/// Every player on its mark in its ceremony motion (after the match's own pose), and the confetti.
pub(super) fn pose(
    cer: Option<Res<Ceremony>>,
    g: Res<super::super::Game>,
    mut figures: Query<(Entity, &super::super::Figure, &Rig, &mut Transform, &mut bevy::mesh::morph::MorphWeights)>,
    mut joints: Query<&mut Transform, Without<super::super::Figure>>,
    kids: Query<&Children>,
    parts: Query<(&Mesh3d, &MeshMaterial3d<crate::gs::GsMaterial>)>,
    mut gs: ResMut<Assets<crate::gs::GsMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(c) = cer else { return };
    for (root, f, rig, mut tf, mut weights) in &mut figures {
        let i = f.0;
        let Some((at, far)) = c.plan.marks.get(i) else { continue };
        tf.translation = Vec3::from(*at);
        // Left-handed is the character's own hand (TParam, or a mod's), not the one played: the select's hand
        // toggle doesn't reach the ceremony
        let hand = g.strong_hand[i];
        let turned = turned_files(g.chars[i]);
        (tf.rotation, tf.scale) = stance(*far, hand, turned);
        // the racket is its own model, placed at the racket joint with its x row times that hand: mirrored back
        // (an x-mirrored left-hander keeps the match's racket, mirrored with the body)
        let racket = if turned { hand } else { 1.0 };
        if let Some(r) = rig.data.joint("Racket") {
            for &part in kids.get(rig.joints[r]).into_iter().flatten() {
                if let Ok(mut pt) = joints.get_mut(part) {
                    pt.scale.x = racket;
                }
            }
        }
        let (s, t) = c.slot[i];
        // the motion's own face on the body's clock (held on its last key past its end), over the match's
        if let Some(face) = &c.faces[i][s] {
            let w = weights.weights_mut();
            w.fill(0.0);
            face.weights(hst_sim::ps2::mul(t.min(face.length), 80.0), w);
            let offset = crate::inspect::face_uv(&rig.data, face, t.min(face.uv_length));
            for (mesh, mat) in parts.iter_many(kids.iter_descendants(root)).flatten() {
                let o = rig.data.parts.iter().position(|p| p.0.id() == crate::cpu_morph::shared(mesh.0.id())).map_or(Vec2::ZERO, |k| offset[k]);
                if gs.get(&mat.0).is_some_and(|g| g.uniform.uv_offset != o) {
                    gs.get_mut(&mat.0).unwrap().uniform.uv_offset = o;
                }
            }
        }
        let Some(clip) = &c.clips[i][s] else { continue };
        for (j, joint) in rig.data.joints.iter().enumerate() {
            if let Ok(mut jt) = joints.get_mut(rig.joints[j]) {
                *jt = joint.rest;
            }
        }
        for (k, track) in clip.tracks.iter().enumerate() {
            let Ok(mut jt) = joints.get_mut(rig.joints[track.node]) else { continue };
            let (rot, pos) = clip.sample(k, t);
            if let Some([x, y, z, w]) = rot {
                jt.rotation = Quat::from_xyzw(-x, -y, -z, w).normalize();
            }
            if let Some(p) = pos {
                jt.translation = Vec3::from(p);
            }
        }
        // the free racket: its node's model-space matrix, as the `Racket` joint's local under its own parent
        if let (Some((free, parent)), Some(r)) = (&c.rackets[i][s], rig.data.joint("Racket")) {
            let model = |j: Option<usize>| {
                let mut m = Mat4::IDENTITY;
                let mut j = j;
                while let Some(k) = j {
                    m = joints.get(rig.joints[k]).map_or(Mat4::IDENTITY, |t| t.to_matrix()) * m;
                    j = rig.data.joints[k].parent;
                }
                m
            };
            let (rot, pos) = free.sample(0, t.min(free.length));
            let local = Transform {
                rotation: rot.map_or(Quat::IDENTITY, |[x, y, z, w]| Quat::from_xyzw(-x, -y, -z, w).normalize()),
                translation: pos.map_or(Vec3::ZERO, Vec3::from),
                ..default()
            };
            let at = model(rig.data.joints[r].parent).inverse() * model(*parent) * local.to_matrix();
            if let Ok(mut jt) = joints.get_mut(rig.joints[r]) {
                *jt = Transform::from_matrix(at);
            }
        }
    }
    if let Some((_, h)) = &c.confetti
        && let Some(mut mesh) = meshes.get_mut(h)
    {
        *mesh = confetti_mesh(&c.flakes);
    }
}

/// The ball, the score panel, the timing balloons and the markers stay off while the ceremony is up.
pub(super) fn hide(
    cer: Option<Res<Ceremony>>,
    mut q: Query<
        &mut Visibility,
        Or<(
            With<super::super::panel::Slot>,
            With<super::super::BalloonView>,
            With<super::super::markers::Marker>,
            With<super::super::BallView>,
        )>,
    >,
) {
    if cer.is_some() {
        for mut v in &mut q {
            *v = Visibility::Hidden;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B897: the match's clock stops on the tail's last tick, once, and nothing counts with no match ended.
    #[test]
    fn tail_stops_the_clock_once() {
        let mut count = 0;
        let mut stops = Vec::new();
        for _ in 0..TAIL + 5 {
            let (c, stop) = tail_step(count, true);
            count = c;
            stops.push(stop);
        }
        assert_eq!(stops.iter().position(|&s| s), Some(TAIL as usize - 1));
        assert_eq!(stops.iter().filter(|&&s| s).count(), 1);
        assert_eq!(count, TAIL);
        assert_eq!(tail_step(count, false), (0, false));
        assert_eq!(tail_step(0, false), (0, false));
    }

    /// The recorded doubles bot match (slot 5): team 0 won with a rating in the narrow band, the near end; the
    /// hand slap clip, team 0 shown at −6.4, players 0/2 slapping hands and 1/3 in their lost motions (3 in the pair 1 didn't take).
    #[test]
    fn bots_doubles() {
        let p = plan(&[false; 4], &[1, 4, 5, 9], 0, false, 60.0);
        assert_eq!((p.shown, p.lost, p.clip, p.turned, p.row, p.voice_now), (0, false, 2, false, 4, false));
        assert_eq!(p.offset, [0.0, 0.0, -6.4]);
        assert_eq!(p.start, vec![HANDS, LOST, HANDS, LOST]);
        assert_eq!(p.marks, vec![([0.75, 0.0, -6.4], false), ([-0.75, 0.0, 6.4], true), ([-0.75, 0.0, -6.4], false), ([0.75, 0.0, 6.4], true)]);
        assert_eq!(p.files[0], ["win/win_01", "hand/hand_00l_m", "lost/lost_01a"].map(String::from));
        assert_eq!(p.files[2][1..], ["hand/hand_01r", "lost/lost_05b"].map(String::from));
        // players 2/3 take the pair their partner didn't: 1 (a) under 4 (b) → b, whatever 2's own table says
        let p = plan(&[false; 4], &[0, 4, 1, 0], 0, false, 60.0);
        assert_eq!([&p.files[1][2], &p.files[3][2], &p.files[2][2]], ["lost/lost_04b", "lost/lost_00a", "lost/lost_01b"]);
        // a 7 among the winners lowers the camera
        assert_eq!(plan(&[false; 4], &[7, 4, 5, 9], 0, false, 90.0).offset[1], -0.4);
    }

    /// B367: every figure faces the camera's side as a stock right-hander does: a stock left-hander (Carol, Will:
    /// `_n` files) as before, mirrored in z; a left-handed mod over a right-handed donor mirrored in x only; a
    /// right-handed mod over Carol or Will turned π. Its forward (+z) row's z sign is what the camera sees.
    #[test]
    fn mods_face_the_camera() {
        let forward = |(q, s): (Quat, Vec3)| (Mat4::from_scale_rotation_translation(s, q, Vec3::ZERO) * Vec4::Z).z;
        for far in [false, true] {
            let right = forward(stance(far, 1.0, false));
            // a stock left-hander's `_n` files face the other way: the z mirror turns them round as the original does
            assert_eq!(stance(far, -1.0, true), (if far { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY }, Vec3::new(1.0, 1.0, -1.0)));
            assert!(forward(stance(far, -1.0, true)) * right < 0.0);
            assert!(forward(stance(far, -1.0, false)) * right > 0.0, "a left-handed mod on a right-hander's files turned its back");
            assert!(forward(stance(far, 1.0, true)) * right < 0.0, "a right-handed mod on `_n` files isn't turned like them");
            // and it is mirrored exactly when left-handed
            assert!(stance(far, -1.0, false).1.x < 0.0 && stance(far, 1.0, true).1 == Vec3::ONE);
        }
        assert!(turned_files(6) && turned_files(11) && !turned_files(1) && !turned_files(5));
    }

    /// Singles, a human beaten by the COM at the far end: the human's side shown, the lost clip lowered, turned
    /// to face it; the row the loser's.
    #[test]
    fn human_lost() {
        let p = plan(&[false, true], &[6, 11], 0, false, 70.0);
        assert_eq!((p.shown, p.lost, p.clip, p.turned, p.row, p.voice_now), (1, true, 1, true, 3, true));
        assert_eq!(p.offset, [0.0, -1.3, 6.4]);
        assert_eq!(p.files[1], ["win/win_11_n", "hand/hand_05l_n", "lost/lost_11b_n"].map(String::from));
        assert_eq!(p.start, vec![WIN, LOST]);
        // ends swapped, the human won: the win clip from the near end of team 1
        let p = plan(&[false, true], &[0, 0], 1, true, 85.0);
        assert_eq!((p.shown, p.clip, p.turned, p.row, p.offset[2]), (1, 0, false, 0, -6.4));
    }

    /// The shown side, clip and banner row for every line-up (B106): `local` from humans and this machine's seats.
    /// B705: the result page's camera against the original's (`research/journal/2026-11-14-b705-gameset-zoom`,
    /// bot doubles won on the near end): on the page's first tick the eye stands 1 m up at (0, −4.3425), looking
    /// level down −z at the mark; 360 ticks on (a quarter turn) at (−2.0575, −6.4), looking down +x; the far end
    /// is the same turned π.
    #[test]
    fn page_orbit() {
        let near = plan(&local(&[false; 4], None), &[0; 4], 0, false, 70.0);
        assert!(!near.turned && near.offset[2] == -6.4);
        let close = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 2e-3);
        let (eye, rows, fov) = orbit(&near, 0.0);
        assert!(close(eye, [0.0, -1.0, -4.3425]) && close(rows[2], [0.0, 0.0, -1.0]), "{eye:?} {rows:?}");
        assert!((fov - 70f32.to_radians()).abs() < 1e-6);
        let (eye, rows, _) = orbit(&near, 360.0);
        assert!(close(eye, [-2.0575, -1.0, -6.4]) && close(rows[2], [1.0, 0.0, 0.0]), "{eye:?} {rows:?}");
        let far = Plan { turned: true, offset: [0.0, 0.0, 6.4], ..near };
        let (eye, rows, _) = orbit(&far, 360.0);
        assert!(close(eye, [2.0575, -1.0, 6.4]) && close(rows[2], [-1.0, 0.0, 0.0]), "{eye:?} {rows:?}");
    }

    /// B903: the camera's time between ticks keeps pace with the frames whether the frame's ticks ran before or after
    /// it's read, holds at the next tick while none comes, and starts over with a new ceremony.
    #[test]
    fn camera_between_ticks() {
        let mut clock = (0, 0.0);
        let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
        // 144 Hz: 0.4167 of a tick a frame
        assert!(close(between(&mut clock, 0, 1.0 / 144.0), 60.0 / 144.0));
        assert!(close(between(&mut clock, 0, 1.0 / 144.0), 120.0 / 144.0));
        // the tick ran before this frame's read: 1.25 ticks on, one of them counted
        assert!(close(between(&mut clock, 1, 1.0 / 144.0), 180.0 / 144.0 - 1.0));
        // read before a due tick ran: past the next tick, nothing lost
        assert!(close(between(&mut clock, 1, 1.0 / 144.0), 240.0 / 144.0 - 1.0));
        assert!(close(between(&mut clock, 1, 1.0 / 144.0), 300.0 / 144.0 - 1.0));
        assert!(close(between(&mut clock, 2, 1.0 / 144.0), 360.0 / 144.0 - 2.0));
        // no tick comes: held two ticks on
        assert!(close(between(&mut clock, 2, 1.0), 2.0));
        let mut clock = (500, 0.3);
        assert!(close(between(&mut clock, 0, 1.0 / 120.0), 0.5));
        // the page's camera half a tick on is half a step round
        let near = plan(&local(&[false; 4], None), &[0; 4], 0, false, 70.0);
        let (a, b, h) = (orbit(&near, 10.0).0, orbit(&near, 11.0).0, orbit(&near, 10.5).0);
        assert!(h[0] < a[0] && h[0] > b[0], "{a:?} {h:?} {b:?}");
    }

    #[test]
    fn shown_side() {
        // (shown, lost, clip, row) at rating 70 (rows 2/3)
        let see = |l: Vec<bool>, winner| {
            let p = plan(&l, &vec![0; l.len()], winner, false, 70.0);
            (p.shown, p.lost, p.clip, p.row)
        };
        let off = |h: &[bool]| local(h, None);
        // vs CPU, singles: the human's side, won or lost
        assert_eq!(see(off(&[true, false]), 0), (0, false, 0, 2));
        assert_eq!(see(off(&[true, false]), 1), (0, true, 1, 3));
        // vs CPU, doubles with a COM partner or two humans on one team
        assert_eq!(see(off(&[true, false, false, false]), 1), (0, true, 1, 3));
        assert_eq!(see(off(&[false, true, false, true]), 1), (1, false, 2, 2));
        // 2 and 4 local players on both sides: the winners
        assert_eq!(see(off(&[true, true]), 1), (1, false, 0, 2));
        assert_eq!(see(off(&[true; 4]), 0), (0, false, 2, 2));
        assert_eq!(see(off(&[true, true, false, false]), 1), (1, false, 2, 2));
        // online 1v1, team 0 wins: 1P's machine its victory, 2P's its defeat
        let h = [true, true];
        assert_eq!(see(local(&h, Some(&[0])), 0), (0, false, 0, 2));
        assert_eq!(see(local(&h, Some(&[1])), 0), (1, true, 1, 3));
        // online 2+2, team 1 wins: seats 1P/2P (players 0/2, team 0) on one machine see their defeat, 3P/4P
        // (players 1/3, team 1) on the other their victory
        let h = [true; 4];
        assert_eq!(local(&h, Some(&[0, 1])), [true, false, true, false]);
        assert_eq!(see(local(&h, Some(&[0, 1])), 1), (0, true, 1, 3));
        assert_eq!(see(local(&h, Some(&[2, 3])), 1), (1, false, 2, 2));
        // a machine with local players on both teams: the winners
        assert_eq!(see(local(&h, Some(&[0, 2])), 1), (1, false, 2, 2));
        // online with a bot in an empty seat: only this machine's seat counts
        assert_eq!(see(local(&[true, false], Some(&[0])), 1), (0, true, 1, 3));
    }

    /// B210: two options alternate per character and kind; the lost pairs of a doubles side stay different.
    #[test]
    fn celebrations_take_turns() {
        let seq: Vec<u8> = (0..6).map(|_| pick(3, 1, 2)).collect();
        assert!(seq.windows(2).all(|w| w[0] != w[1]), "{seq:?}");
        let mut p = plan(&[false; 4], &[1, 6, 5, 6], 0, false, 60.0);
        let mut seen = Vec::new();
        for _ in 0..4 {
            vary_lost(&mut p, &[1, 6, 5, 6], 0);
            assert_ne!(p.files[1][LOST], p.files[3][LOST]);
            assert!(p.files[1][LOST].ends_with("_n"));
            seen.push(p.files[1][LOST].clone());
        }
        assert!(seen.windows(2).all(|w| w[0] != w[1]), "{seen:?}");
    }

    #[test]
    fn banner_and_plate() {
        let p = plan(&[false; 4], &[0; 4], 1, false, 70.0);
        let q = quads(&p, true);
        // F39: row 2's own crisp picture, where the disc's sheet row was
        assert_eq!((q[0].tex, q[0].src, q[0].dst), (Tex::Own(super::super::banner_art::ROW + 2), [0.0, 0.0, 256.0, 80.0], [192.0, 360.0, 256.0, 80.0]));
        assert_eq!((q[7].rgb, q[10].src), ([67.0, 101.0, 127.0], [0.0, 32.0, 96.0, 32.0]));
        assert_eq!(quads(&p, false).len(), 1);
    }

    /// B761: the warm-up flake is out of sight and laid out as the confetti.
    #[test]
    fn warm_flake_behind_the_eye() {
        let m = warm_mesh();
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = m.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!("positions") };
        assert!(p.len() == 4 && p.iter().all(|v| v[2] > 0.5), "{p:?}");
        // the confetti's own layout, so the pipeline it builds is the confetti's
        let real = confetti_mesh(&[]);
        assert_eq!(m.get_mesh_vertex_buffer_layout(&mut Default::default()).0.layout(), real.get_mesh_vertex_buffer_layout(&mut Default::default()).0.layout());
    }

    /// B756: the confetti is one mesh, a quad per flake, the farthest flake's quad first.
    #[test]
    fn confetti_one_mesh() {
        let flake = |z: f32, rgba: [f32; 4]| Flake { at: Vec3::new(0.0, 0.0, z), axis: Vec3::Y, spin: 0.0, phase: 0.0, rgba };
        let m = confetti_mesh(&[flake(-1.0, [1.0, 0.0, 0.0, 1.0]), flake(-3.0, [0.0, 1.0, 0.0, 1.0])]);
        assert_eq!((m.count_vertices(), m.indices().map(|i| i.len())), (8, Some(12)));
        let Some(bevy::mesh::VertexAttributeValues::Float32x4(c)) = m.attribute(Mesh::ATTRIBUTE_COLOR) else { panic!("colours") };
        assert_eq!((c[0], c[4]), ([0.0, 1.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0]));
    }

    #[test]
    fn confetti_wraps() {
        assert_eq!(wrap(1.8, 1.7), -1.6000001);
        assert_eq!(wrap(-0.5, 1.7), -0.5);
    }
}

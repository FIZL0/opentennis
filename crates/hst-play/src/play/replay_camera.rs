//! The instant replay's cameras (`hst_sim::cutaway::ReplayPicks`): while a replay runs, the match camera gives way
//! to scripted shots picked from the point as it was played. Each live point keeps its shots (tick, hitter, the
//! ball's class, a recorder kind); the replay starts on a tracking shot, cuts to a shot of the serve 10 ticks
//! before it, back to tracking 10 ticks after, to a shot of each marked shot (the point's winning shot) from the
//! hitter's swing, and once the last shot's window is over (or the point is all but over) to a closing shot that
//! holds until the post-point cut-away takes over (B996; after the match-ending point it holds to the end). △ starts a replay over (B992) as the match's next
//! replay: its own tracking pair from the serve, the lists' counters running on.

use bevy::prelude::*;
use hst_sim::cutaway::{self, CameraShot, IDENTITY, Look, M4, ReplayCameras, ReplayPicks, Shot};

use super::{Figure, Game, Phase, Player};
use crate::Args;
use crate::character::Motion;

/// A shot of the point, as the game's shot recorder keeps it.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct Rec {
    tick: i32,
    hitter: usize,
    /// The ball's class at the hit (6 for a dive, 4 for the △ smash).
    ty: u8,
    /// 0 a plain shot; 3 (6 after a smash) the point's winning shot.
    kind: u8,
    /// Ticks from the hitter's swing to the hit.
    lead: i32,
    /// The ball at the hit, and the hitter's [`At`] frames.
    pos: [f32; 4],
    at: At,
    /// B1014: the tick the ball first bounced after the hit (0: it didn't).
    #[serde(default)]
    land: i32,
}

/// What the recorder keeps of its subject for the replay's frames: the facing (z) and the place in the subject's
/// body frame of their Spine2 (on the ground), head frame, head bone, Spine2 and Pelvis.
type At = [[[f32; 4]; 2]; 5];

/// Taken at each shot's start: the last hitter and the one before, the subject of the coming record (the player
/// who'll hit it; past the last shot the one who didn't hit last) and its frames, the next record's hitter, and the
/// view from the coming hit's spot along the ball (frame 17).
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Snap {
    roles: [usize; 2],
    subject: usize,
    at: Option<At>,
    next: usize,
    spot: M4,
}

#[derive(Resource, Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct ReplayCamera {
    /// Shared, as the director's (B958).
    shots: std::sync::Arc<[CameraShot]>,
    pub(super) picks: ReplayPicks,
    /// The last point played (its shots and the tick it ended), and the one a replay shows.
    live: Vec<Rec>,
    live_end: i32,
    recs: Vec<Rec>,
    end: i32,
    swing_from: [i32; 4],
    swinging: [bool; 4],
    post: bool,
    /// Hits seen this point, and the last hitter and the one before (the server and receiver before the serve).
    hits: i32,
    roles: [usize; 2],
    /// Replays this match, from −1.
    replay: i32,
    on: bool,
    /// B992: the match's replay count when this one started (△ starts it over as the next).
    #[serde(default)]
    count: i32,
    /// B1000: the cut-aways' side as this replay started (`cutaway::replay_mirror`).
    #[serde(default)]
    side: bool,
    /// B1025: the server was tossing the tick before.
    #[serde(default)]
    tossing: bool,
    /// B1003: the closing shots that come round higher by turns started so far (`cutaway::closing_step`).
    #[serde(default)]
    closing: u32,
    /// The next shot to come (the recorder's index), its pick tick, the window's end, the closing shot is on.
    next: usize,
    pick_at: i32,
    window: i32,
    listed: bool,
    closed: bool,
    shot: Option<Shot>,
    /// The point's end record (its subject and frames), live and replayed.
    live_tail: Option<(usize, At)>,
    tail: Option<(usize, At)>,
    /// The live point's last bounce (frame 11) and the bounces counted so far.
    bounce: M4,
    bounces: i32,
    /// From the coming hit's spot along the ball (frame 14), and the pick's snapshot.
    spot: M4,
    snap: Option<Snap>,
    /// B1014: the still shot's eye, the close-up's last view (frame 112).
    #[serde(default)]
    still: M4,
    /// B1029b: the replay's first drawn tick has come (`hold`); the first shot of an unmarked own replay holds the
    /// replay (no picks) and the tick it hands over to the shot numbered after it (0 none).
    #[serde(default)]
    drawn: bool,
    #[serde(default)]
    opened: bool,
    #[serde(default)]
    hand_over: i32,
    /// B1029b: the shot the first shot hands over to; the frames the shot showing has been drawn.
    #[serde(default)]
    hand_to: u8,
    #[serde(default)]
    drawn_frames: u32,
    /// B1057: the tracking pair replays show (`cutaway::ReplayPicks::tracking`): the times △ started one over this match.
    #[serde(default)]
    changes: i32,
    /// B1062: how the shot showing was picked, to pick again on a court mod when it can't see the play (`None`: not
    /// from a list).
    #[serde(skip)]
    pick: Option<sight::Pick>,
    /// B1092: the view easing onto the role frames' new players within a shot.
    #[serde(default)]
    ease: role_ease::RoleEase,
}

impl ReplayCamera {
    pub(super) fn new(shots: Vec<CameraShot>, lists: ReplayCameras) -> Self {
        ReplayCamera {
            shots: shots.into(),
            picks: ReplayPicks::new(lists),
            live: vec![],
            live_end: 0,
            recs: vec![],
            end: 0,
            swing_from: [0; 4],
            swinging: [false; 4],
            post: false,
            hits: 0,
            roles: [0, 1],
            replay: -1,
            on: false,
            count: 0,
            side: false,
            tossing: false,
            closing: 0,
            next: 0,
            pick_at: 0,
            window: 0,
            listed: false,
            closed: false,
            shot: None,
            live_tail: None,
            tail: None,
            bounce: IDENTITY,
            bounces: 0,
            spot: IDENTITY,
            snap: None,
            still: IDENTITY,
            drawn: false,
            opened: false,
            hand_over: 0,
            hand_to: 0,
            drawn_frames: 0,
            changes: 0,
            pick: None,
            ease: Default::default(),
        }
    }

    /// A replayed close line call starts the fast-forwarded replay's first shot over.
    pub(super) fn reset_cut(&mut self) {
        self.picks.serve = 0;
    }

    /// A close-up shot (modes 0x56..0x59) is on: replayed footfalls sound (`sound::step`).
    pub(super) fn close_up(&self) -> bool {
        self.on && self.shot.as_ref().is_some_and(|s| (0x56..=0x59).contains(&s.number))
    }

    /// B990: a replayed smash throws full-size clods only under the replay's wide tracking shots (shots 6..10);
    /// under any other replay shot, close-ups included, or none, they're smaller (`BounceBits::replay`'s `far`).
    pub(super) fn full_size_smash(&self) -> bool {
        self.on && self.shot.as_ref().is_some_and(|s| (6..=10).contains(&s.number))
    }

    /// B1085: a replay camera shot is on screen (`net_hide` gives it the cut-away rules).
    pub(super) fn shot_on(&self) -> bool {
        self.on && self.shot.is_some()
    }

    /// B1016: the still shot is on screen (`speed_lines` draws over it).
    fn still_on(&self) -> bool {
        self.on && self.shot.as_ref().is_some_and(|s| s.number == cutaway::STILL)
    }

    fn start(&mut self, n: u8, listed: bool) {
        info!("replay camera {n:#x}");
        let mut shot = Shot::new(&self.shots, n, cutaway::replay_mirror(n, self.side));
        shot.raise(cutaway::closing_step(self.closing));
        if cutaway::CLOSING_RAISED.contains(&n) {
            self.closing += 1;
        }
        self.shot = Some(shot);
        self.listed = listed;
        self.drawn_frames = 0;
        self.snap = None; // taken by `show`
        self.pick = None;
    }

    /// B1057: the tracking shot: the pair and the shot in it both follow the match's △ changes (the original: 0x6 on
    /// every replay with no △; 0x15 from the first △ on, every later replay too, never 0x14; then 0x10, 0x9 as B992 saw).
    fn tracking(&mut self, players: usize) -> u8 {
        self.picks.tracking = self.changes as usize;
        self.picks.tracking(self.changes, players)
    }

    /// The coming record's subject and frames (the game's rule for the end record: the one before the last
    /// hitter, or the next player when they're the same).
    fn coming(&self, i: usize) -> Option<(usize, Option<At>)> {
        match self.recs.get(i) {
            Some(r) => Some((r.hitter, Some(r.at))),
            None => self.tail.map(|(s, at)| (s, Some(at))),
        }
    }
}

/// Upright on the ground under the player, facing the way they face.
fn body(p: &Player) -> M4 {
    let [fx, _, fz, _] = p.body.face.dir;
    [[fz, 0.0, -fx, 0.0], [0.0, 1.0, 0.0, 0.0], [fx, 0.0, fz, 0.0], [p.pos[0], 0.0, p.pos[2], 1.0]]
}

/// Player `i`'s live frames as the game keeps them: body, head frame, head bone (turned like the head frame, without
/// its lift), Spine2 and Pelvis (turned the same way). Without a posed skeleton all are the body.
fn live(g: &Game, q: &Query<(&Figure, &Motion)>, i: usize) -> [M4; 5] {
    let p = &g.players[i];
    let b = body(p);
    let pos = [p.pos[0], p.pos[1], p.pos[2], 1.0];
    let bones = q.iter().find(|(f, _)| f.0 == i).and_then(|(_, m)| {
        let bone = |n| drawn_bone(p, &g.data[i], m, pos, n);
        Some((bone("Bip01Head")?, bone("Bip01Spine2")?, bone("Bip01Pelvis")?))
    });
    let Some((h, s, pv)) = bones else { return [b; 5] };
    let head = cutaway::head_frame(&h, p.hand < 0.0);
    let mut bone = head;
    bone[3][1] += 0.2;
    let turn = |m: M4| [m[1], m[0], m[2].map(|v| -v), m[3]];
    [b, head, bone, turn(s), turn(pv)]
}

/// A bone of player `p` as drawn (B366): a mod's own clip for the motion (its reactions can face another way than
/// the donor's the game plays) on its own clock, else the gameplay clip, so a shot frames the body on screen.
fn drawn_bone(p: &Player, data: &crate::character::CharacterData, m: &Motion, pos: [f32; 4], name: &str) -> Option<M4> {
    super::cutaway::bone(p, data, m.id, m.sets, super::cutaway::drawn_time(data, m), pos, name)
}

/// The recorder's [`At`] of player `i` now.
fn at(g: &Game, q: &Query<(&Figure, &Motion)>, i: usize) -> At {
    let [b, head, bone, spine, pelvis] = live(g, q, i);
    let ground = [spine[3][0], 0.0, spine[3][2], 1.0];
    let local = |w: [f32; 4]| {
        let d = [w[0] - b[3][0], w[1] - b[3][1], w[2] - b[3][2]];
        let c = |k: usize| d[0] * b[k][0] + d[1] * b[k][1] + d[2] * b[k][2];
        [c(0), c(1), c(2), 1.0]
    };
    [(spine[2], ground), (head[2], head[3]), (bone[2], bone[3]), (spine[2], spine[3]), (pelvis[2], pelvis[3])]
        .map(|(z, w)| [z, local(w)])
}

/// The recorded frames rebuilt on the subject's live body: upright along each recorded facing.
fn rebuilt(at: &At, b: &M4) -> [M4; 5] {
    at.map(|[z, l]| cutaway::facing(z, std::array::from_fn(|i| b[3][i] + l[0] * b[0][i] + l[1] * b[1][i] + l[2] * b[2][i])))
}

/// B995: how far the replay's eye stays above the ground under it (the original's lowest replay eyes sit 1 cm up).
const CLEAR: f32 = 0.01;

/// B995: what a replay's eye stays above: the court mod's flat pieces lying on its ground, up to half a metre high
/// (a layer of leaves over the court surface, a raised walk), as triangles in game space. Empty on a disc court:
/// its ground is the court plane.
#[derive(Resource, Default)]
pub(super) struct ReplayFloor(Vec<[Vec3; 3]>);

impl ReplayFloor {
    /// The ground's height under `eye` (game space: up is −y).
    fn under(&self, eye: [f32; 3]) -> f32 {
        let (x, z) = (eye[0], eye[2]);
        self.0.iter().fold(0.0f32, |top, t| {
            let side = |a: Vec3, b: Vec3| (b.x - a.x) * (z - a.z) - (b.z - a.z) * (x - a.x);
            let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
            if !(s.iter().all(|&s| s >= 0.0) || s.iter().all(|&s| s <= 0.0)) {
                return top;
            }
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            top.min(t[0].y - (n.x * (x - t[0].x) + n.z * (z - t[0].z)) / n.y)
        })
    }

    /// Keeps `eye` [`CLEAR`] above the ground under it.
    fn lift(&self, eye: &mut [f32; 3]) {
        eye[1] = eye[1].min(self.under(*eye) - CLEAR);
    }
}

/// B995: the replay floor's triangles, built again whenever a match (or its court mod) is set up.
pub(super) fn floor(mut commands: Commands, court: Option<Res<crate::mods_court::MatchCourt>>, g: Option<Res<Game>>) {
    let Some(g) = g else { return };
    if !g.is_added() && !court.as_ref().is_some_and(|c| c.is_added()) {
        return;
    }
    let tris = court.map_or_else(Vec::new, |c| crate::court_mod::solid(&c.0, g.players.len() <= 2));
    let flat = |t: &[Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]).try_normalize().is_some_and(|n| n.y.abs() >= 0.9);
    let low = |t: &[Vec3; 3]| t.iter().all(|v| (-0.5..0.05).contains(&v.y));
    commands.insert_resource(ReplayFloor(tris.into_iter().filter(|t| flat(t) && low(t) && t.iter().any(|v| v.y < -0.001)).collect()));
}

/// B995 (user 2026-12-08): nothing culled and nothing hidden or moved out of the way while a replay runs
/// (`crate::cull::Off`: the eye's hide passes, the crowd's cull and a court mod's clear view all stand down).
pub(super) fn uncull(mut commands: Commands, g: Option<Res<Game>>, mut held: Local<bool>) {
    crate::cull::hold(&mut commands, g.is_some_and(|g| g.instant.replaying), &mut held);
}

/// B995's systems: the replay floor and the replay's cull hold.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<ReplayFloor>().add_systems(Update, (floor, uncull));
    app.init_resource::<sight::ReplaySight>().add_systems(Update, sight::build);
    app.add_systems(Update, sight::clears);
    // after the match camera's rig, which drops the roll
    app.add_systems(Update, tilt::tilt.after(super::camera).before(crate::character::animate));
    speed_lines::plugin(app);
}

pub(super) fn step(
    mut g: ResMut<Game>,
    mut rc: ResMut<ReplayCamera>,
    args: Res<Args>,
    q: Query<(&Figure, &Motion)>,
    ground: Option<Res<ReplayFloor>>,
    director: Option<ResMut<super::cutaway::Director>>,
    virt: Option<Res<Time<Virtual>>>,
    pace: Option<Res<super::replay_pace::Pace>>,
    sight: Option<ResMut<sight::ReplaySight>>,
) {
    let rc = &mut *rc;
    let t = g.instant.ticks;
    // B996: the replay's post-point cut-away has taken the camera: the closing shot is over
    let cut_away = director.as_ref().is_some_and(|d| d.on_screen());
    for (i, p) in g.players.iter().enumerate() {
        let s = p.swing.is_some();
        if s && !rc.swinging[i] {
            rc.swing_from[i] = t;
        }
        rc.swinging[i] = s;
    }
    let toss = g.phase == Phase::Serve && g.serving.toss.is_some();
    let was_tossing = std::mem::replace(&mut rc.tossing, toss);
    let toss_began = toss && !was_tossing;
    if g.shots < rc.hits {
        // a new point (or the replay back at its serve)
        rc.hits = 0;
        rc.roles = [g.score.server as usize, g.score.receiver as usize];
    }
    if g.shots > rc.hits {
        rc.hits = g.shots;
        rc.roles = [g.last_hitter as usize, if g.shots == 1 { rc.roles[1] } else { rc.roles[0] }];
        if !g.instant.replaying {
            if g.shots == 1 {
                rc.live.clear();
            }
            let h = g.last_hitter as usize;
            let ty = match (g.shot.class, g.shot.kind) {
                _ if g.players[h].dive.is_some() => 6,
                (3, 1) => 4,
                (c, _) => c,
            };
            let lead = if g.shots == 1 { 0 } else { t - rc.swing_from[h] };
            // ponytail: a human's strong shots are kind 1 in the game (from a character stat and the ball's speed);
            // every shot is plain here, as every bot shot is
            let b = g.flight.ball.pos;
            rc.live.push(Rec { tick: t, hitter: h, ty, kind: 0, lead, pos: [b[0], b[1], b[2], 1.0], at: at(&g, &q, h), land: 0 });
        }
    }
    if !g.instant.replaying {
        // the point's last bounce, turned to face from the last hitter's side to the other
        if g.flight.bounces < rc.bounces {
            rc.bounces = 0;
        }
        if g.flight.bounces > rc.bounces {
            rc.bounces = g.flight.bounces;
            let (v, l) = (g.flight.ball.vel, g.flight.landing.0);
            let m = cutaway::facing([v[0], 0.0, v[2], 0.0], [l[0], 0.0, l[2], 1.0]);
            let [a, b] = rc.roles.map(|i| g.players[i].pos);
            let away = m[2][0] * (b[0] - a[0]) + m[2][2] * (b[2] - a[2]) < 0.0;
            rc.bounce = if away { [m[0].map(|v| -v), m[1], m[2].map(|v| -v), m[3]] } else { m };
            if let Some(r) = rc.live.last_mut()
                && r.land == 0
            {
                r.land = t;
            }
        }
    }
    let post = g.phase == Phase::Post;
    if post && !rc.post && !g.instant.replaying {
        rc.live_end = t;
        let n = g.players.len();
        rc.live_tail = match rc.live.as_slice() {
            [.., x, y] if x.hitter != y.hitter => Some(x.hitter),
            [.., y] => Some((y.hitter + 1) % n),
            [] => None,
        }
        .map(|s| (s, at(&g, &q, s)));
        // the point's winning shot (not an ace) is marked
        let won = |r: &Rec| r.hitter as i32 & 1 == g.post_winner & 1;
        if let [_, .., last] = rc.live.as_mut_slice()
            && won(last)
        {
            last.kind = if last.ty == 3 { 6 } else { 3 };
        }
    }
    rc.post = post;

    // ponytail: the game's closing shot holds into its match-over phase; the port starts the next match instead
    // (`Next::MatchOver`), so the match camera takes over where the replay ends
    if !g.instant.replaying {
        if rc.on {
            rc.on = false;
            rc.shot = None;
            g.prev_view = g.cam.view; // a cut doesn't blend
        }
        return;
    }
    let look = |i: usize| Look { costume: args.outfits.get(i).copied().unwrap_or(0) as i32, character: g.chars[i] };
    // B992: △ started it over: the next replay's cameras from its serve
    let restart = rc.on && rc.count != g.instant.replays;
    if restart {
        (rc.on, rc.shot) = (false, None);
    }
    // B1057: replays track on the first pair until △ changes it, then on the next pair, later replays too (the
    // original's 37 replays over two matches with no △ all showed 0x6; after one △, every later one showed 0x15)
    if restart {
        rc.changes += 1;
    }
    if !rc.on {
        rc.on = true;
        rc.count = g.instant.replays;
        rc.replay += 1;
        if let Some(mut d) = director {
            rc.side = d.replay_side();
        }
        // the last point played is the one replayed
        (rc.recs, rc.end, rc.tail) = (rc.live.clone(), rc.live_end, rc.live_tail);
        rc.spot = rc.recs.first().map_or(IDENTITY, |r| cutaway::facing([0.0; 4], r.pos));
        (rc.next, rc.window, rc.closed) = (0, 0, false);
        (rc.drawn, rc.opened, rc.hand_over) = (false, false, 0);
        if g.instant.decision.reset_cut {
            rc.reset_cut();
        }
        let n = rc.tracking(g.players.len());
        rc.start(n, false);
        rc.pick = Some(sight::Pick::Tracking);
        rc.pick_at = rc.recs.first().map_or(0, |r| r.tick + rc.picks.lists.windows[0].0 as i32);
    }
    if let Some(pace) = pace.as_deref() {
        hold::first_drawn(rc, pace, t);
    }
    hold::hand_over(rc, t);
    if g.instant.replaying {
        // the hit just replayed: the next recorded shot's pick is set from its kind and the hitter's swing
        if rc.next < rc.hits as usize {
            rc.next = rc.hits as usize;
            // B1014: a close-up that hands over to the still shot does so at its hit
            if let Some(r) = rc.recs.get(rc.next - 1).copied()
                && let Some(prev) = rc.shot.as_ref().filter(|s| rc.listed && s.hands_to_still())
            {
                let prev = prev.clone();
                rc.start(cutaway::STILL, true);
                rc.still = prev.cam;
                let land = if r.land > r.tick { r.land } else { r.tick + cutaway::STILL_TICKS };
                rc.shot.as_mut().unwrap().blend_from(&prev, land - r.tick);
                rc.window = r.tick + cutaway::STILL_TICKS;
            }
            if let Some(r) = rc.recs.get(rc.next) {
                let v = g.flight.ball.vel;
                rc.spot = cutaway::facing([v[0], v[1], v[2], 0.0], r.pos);
            }
            rc.pick_at = match rc.recs.get(rc.next) {
                Some(r) if r.kind != 0 => {
                    if r.lead != 0 && matches!(r.kind, 1 | 2 | 3 | 6) {
                        r.tick - r.lead
                    } else {
                        r.tick + rc.picks.lists.windows[r.kind as usize].0 as i32
                    }
                }
                Some(_) => rc.pick_at,
                None => 0,
            };
        }
        // B1025: the serve's camera is picked as the server begins the toss (the original's recorder notes the toss),
        // so a replay a button asked for opens on it, as the original's do (context/b1025: □ on slots 3 and 4), not
        // on a tracking shot that hands over to it just before the serve
        if toss_began && rc.next == 0 && rc.pick_at > t && rc.recs.first().is_some_and(|r| r.ty == 0) {
            rc.pick_at = t;
        }
        if let Some(r) = rc.recs.get(rc.next).copied()
            && rc.pick_at != 0
            && t == rc.pick_at
            && !rc.opened
            && !pace.as_deref().is_some_and(|p| hold::unseen_unmarked(rc, p))
        {
            rc.window = r.tick + rc.picks.lists.windows[r.kind as usize].1 as i32;
            if rc.pick_starts(&r) {
                let n = rc.picks.shot(r.ty, look(r.hitter));
                rc.start(n, true);
                rc.pick = Some(sight::Pick::Shot(r.ty, look(r.hitter)));
                // B1014: a close-up from the hitter's swing tilts in by the hit
                if r.tick > t
                    && let Some(s) = rc.shot.as_mut()
                {
                    s.roll_in(r.tick - t);
                }
            }
        }
        // B1029b: a tracking shot (unlisted) never holds off the closing shot
        let last = rc.next >= rc.recs.len();
        if (rc.listed || last) && !rc.closed {
            let near_end = rc.end - 4;
            if last && (t == rc.window || (near_end < rc.window && near_end < t)) {
                rc.closed = true;
                let [a, b] = rc.roles;
                let n = rc.picks.end(look(a), look(b));
                rc.start(n, true);
                rc.pick = Some(sight::Pick::End(look(a), look(b)));
            } else if rc.listed && t == rc.window && pace.as_deref().is_some_and(|p| hold::keeps(rc, p, t)) {
                // B1029b: the shot showing holds half a second, and a tracking shot that would only flash is skipped
                rc.window = t + 1;
            } else if rc.listed && t == rc.window {
                let n = rc.tracking(g.players.len());
                rc.start(n, false);
                rc.pick = Some(sight::Pick::Tracking);
            }
        }
    }
    if cut_away && g.instant.replaying {
        rc.shot = None;
    }
    // B1014: the last tick's slow-motion frames (each tick lasts 1 / speed frames) move the shot's ease clock on
    if let (Some(v), Some(s)) = (virt, rc.shot.as_mut())
        && s.fov != 0.0
    {
        s.held_frames(((1.0 / v.relative_speed().max(1.0 / 60.0)).round() as u32).saturating_sub(1));
    }
    if let Some(pace) = pace.as_deref() {
        hold::count(rc, pace, t);
    }
    rc.ease.frames = pace.as_deref().map_or(1, |p| p.frames(t));
    let none = ReplayFloor::default();
    let ground = ground.as_deref().unwrap_or(&none);
    match sight {
        Some(mut sight) => sight::show(&mut g, rc, &q, ground, &mut sight, cut_away),
        None => show(&mut g, rc, &q, ground),
    }
}

/// Steps the shot and shows it, on the game's reference frames: the last hitter and the one before (live and as
/// at the shot's start), the coming record's subject (its frames as recorded at the hit, carried on their live body)
/// and the next hitter, the ball, the point's last bounce and court spots.
fn show(g: &mut Game, rc: &mut ReplayCamera, q: &Query<(&Figure, &Motion)>, ground: &ReplayFloor) {
    if rc.shot.is_none() {
        return;
    }
    let snap = rc.snap.unwrap_or_else(|| {
        let (subject, at) = rc.coming(rc.next).unwrap_or((rc.roles[0], None));
        let next = rc.recs.get(rc.next + 1).map_or(subject, |r| r.hitter);
        Snap { roles: rc.roles, subject, at, next, spot: rc.spot }
    });
    rc.snap = Some(snap);
    let roles = role_ease::Roles { last: rc.roles[0], before: rc.roles[1], coming: rc.next };
    let refs = Refs::of(g, rc, q, &snap, roles);
    // B1092: a hit changes the role frames' players; within a shot the view eases onto them from the old ones' view
    let (first, holds) = rc.shot.as_ref().map_or((true, false), |s| (s.fov == 0.0, s.holds_frames()));
    let eased = rc.ease.step(first, holds, roles).map(|(from, t)| match from {
        role_ease::From::Roles(r) => (Some(Refs::of(g, rc, q, &snap, r)), None, t),
        role_ease::From::View(v) => (None, Some(v), t),
    });
    let shot = rc.shot.as_mut().unwrap();
    shot.step(|i| refs.frame(i));
    // B1014: tilted by its roll (the close-ups)
    g.cam.view = shot.rolled();
    if let Some((old, held, t)) = eased {
        let from = match (old, held) {
            (Some(old), _) => {
                shot.build(&|i| old.frame(i));
                let from = shot.rolled();
                shot.build(&|i| refs.frame(i));
                from
            }
            (None, held) => held.unwrap_or(g.cam.view),
        };
        g.cam.view = role_ease::blend(&from, &g.cam.view, t);
    }
    rc.ease.drawn(g.cam.view);
    ground.lift(&mut g.cam.view.eye);
    if first {
        g.prev_view = g.cam.view; // a cut doesn't blend
    }
}

/// A shot's reference frames this tick, with its changing role frames on the players `roles` names.
struct Refs {
    a: [M4; 5],
    b: [M4; 5],
    sa: [M4; 5],
    sb: [M4; 5],
    current: Option<[M4; 5]>,
    recorded: Option<[M4; 5]>,
    subject: [M4; 5],
    next: [M4; 5],
    ball: M4,
    bounce: M4,
    spot: M4,
    snap_spot: M4,
    still: M4,
    side: f32,
}

impl Refs {
    fn of(g: &Game, rc: &ReplayCamera, q: &Query<(&Figure, &Motion)>, snap: &Snap, roles: role_ease::Roles) -> Self {
        let [a, b] = [roles.last, roles.before].map(|i| live(g, q, i));
        let [sa, sb] = snap.roles.map(|i| live(g, q, i));
        let (subject, next) = (live(g, q, snap.subject), live(g, q, snap.next));
        let (cur, cur_at) = rc.coming(roles.coming).unwrap_or((snap.subject, None));
        let current = cur_at.map(|at| rebuilt(&at, &live(g, q, cur)[0]));
        let recorded = snap.at.map(|at| rebuilt(&at, &subject[0]));
        let v = g.flight.ball.vel;
        let p = g.flight.ball.pos;
        let ball = cutaway::facing([v[0], v[1], v[2], 0.0], [p[0], p[1], p[2], 1.0]);
        let side = if a[0][3][2] < 0.0 { -6.4 } else { 6.4 };
        Refs { a, b, sa, sb, current, recorded, subject, next, ball, bounce: rc.bounce, spot: rc.spot, snap_spot: snap.spot, still: rc.still, side }
    }

    /// The game's reference frame `i`.
    fn frame(&self, i: u8) -> M4 {
        let row = |f: &[M4; 5]| f[(i as usize - 19) / 16];
        match i {
            // B1014: "no frame", the identity with no spot (w 0, as the original keeps it): the close-ups that read
            // it aim by it
            0 => [IDENTITY[0], IDENTITY[1], IDENTITY[2], [0.0; 4]],
            // the far court half's spot, turned round (frame 4 mirrored)
            5 => [[-1.0, 0.0, 0.0, 0.0], IDENTITY[1], [0.0, 0.0, -1.0, 0.0], [0.0, 0.0, self.side, 1.0]],
            // the net's top at the court centre
            7 => [IDENTITY[0], IDENTITY[1], IDENTITY[2], [0.0, -0.91, 0.0, 1.0]],
            8 | 9 | 10 | 12 => self.ball,
            11 => self.bounce,
            14 => self.spot,
            17 => self.snap_spot,
            cutaway::STILL_FRAME => self.still,
            19 | 35 | 51 | 67 | 83 => row(&self.a),
            20 | 36 | 52 | 68 | 84 => row(&self.b),
            21 | 37 | 53 | 69 | 85 => row(&self.sa),
            22 | 38 | 54 | 70 | 86 => row(&self.sb),
            23 | 39 | 55 | 71 | 87 => self.current.map_or(IDENTITY, |f| f[(i as usize - 23) / 16]),
            24 | 40 | 56 | 72 | 88 => self.recorded.map_or(IDENTITY, |f| f[(i as usize - 24) / 16]),
            25 | 41 | 57 | 73 | 89 => self.subject[(i as usize - 25) / 16],
            26 | 42 | 58 | 74 | 90 => self.next[(i as usize - 26) / 16],
            // the court centre: 1, 113, 114 and 120 (the original's replays leave them at identity) and the rest
            _ => IDENTITY,
        }
    }
}

impl super::snapshot::Wire for ReplayCamera {}

mod speed_lines;

/// B1062: on a court mod, replay shots that can't see the play give way.
pub(super) mod sight;

/// B1029b: how long replay shots hold once drawn.
mod hold;

/// B1092: role frames ease onto a new player within a shot.
mod role_ease;

pub(super) mod shared;

/// B1142: the replay shots' roll on the picture.
mod tilt;

/// B1028a: the match camera kept apart from the replay camera's views while a replay re-runs its point.
pub(super) fn shared_plugin(app: &mut App) {
    app.init_resource::<shared::MatchCam>().add_systems(
        FixedUpdate,
        (shared::put_back.after(super::remember).before(super::control), shared::keep.after(super::simulate).before(super::cutaway::step)),
    );
}

#[cfg(test)]
mod feel;

/// B1092: replay cameras turn smoothly within a shot.
#[cfg(test)]
mod smooth_tests;

/// B1029: replay shots' choice and hold.
#[cfg(test)]
mod hold_tests;

/// B1057: replays a button asked for, against the original's.
#[cfg(test)]
mod asked_tests;

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::{CLEAR, ReplayCamera, ReplayFloor};
    use crate::{Args, GameSpace};

    const ISO: &str = hst_data::fixture::ISO_PATH;

    /// The bot match's match-ending point replays on the tracking shot, the serve's shot, the winning shot's and a
    /// closing shot that holds to its end, with no cut-away during or after it.
    #[test]
    fn the_match_point_replay_cuts_and_holds_its_closing_shot() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.insert_resource(Args { iso: ISO.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 1, pads: None });
        app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
        app.init_resource::<tick_input::TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_systems(Startup, setup);
        app.init_resource::<instant_replay::Recorder>();
        app.add_plugins(cutaway::plugin);
        app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, instant_replay::run).chain());
        app.update();
        let (mut cams, mut after, mut over) = (vec![], 0, false);
        for _ in 0..60 * 60 * 30 {
            app.world_mut().run_schedule(FixedUpdate);
            let (g, rc) = (app.world().resource::<Game>(), app.world().resource::<ReplayCamera>());
            let n = rc.shot.as_ref().map(|s| s.number);
            if g.instant.replaying {
                assert!(!app.world().resource::<cutaway::Director>().showing(), "a cut-away during the replay");
                over |= g.score.match_over;
                if cams.last() != Some(&n) {
                    cams.push(n);
                }
            } else if !cams.is_empty() {
                assert!(over, "the replayed point didn't end the match");
                assert_eq!(n, None, "the replay camera outlived the replay");
                assert!(!app.world().resource::<cutaway::Director>().showing(), "a cut-away after the replay");
                after += 1;
                if after == 120 {
                    break;
                }
            }
        }
        eprintln!("replay cameras {:x?}", cams);
        let lists = &app.world().resource::<ReplayCamera>().picks.lists;
        assert_eq!(after, 120, "no replay ran to match over");
        assert_eq!(cams[0], Some(lists.tracking[0][0]), "didn't start on the first tracking shot");
        assert!(cams.contains(&Some(0x1d)), "no serve shot");
        assert!(lists.end.iter().flatten().any(|&e| Some(e) == *cams.last().unwrap()), "didn't close on an end shot");
    }

    /// B992: △ during the match point's replay starts it over as the match's next replay: on that replay's tracking
    /// shot (the pair after the first, its counter running on), counted as asked.
    #[test]
    fn triangle_starts_the_replay_over_on_the_next_tracking_shot() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.insert_resource(Args { iso: ISO.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 1, pads: None });
        app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
        app.init_resource::<tick_input::TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_systems(Startup, setup);
        app.init_resource::<instant_replay::Recorder>();
        app.add_plugins(cutaway::plugin);
        app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, instant_replay::run).chain());
        app.update();
        let (mut pressed, mut first) = (false, None);
        for _ in 0..60 * 60 * 30 {
            app.world_mut().run_schedule(FixedUpdate);
            let (g, rc) = (app.world().resource::<Game>(), app.world().resource::<ReplayCamera>());
            if !g.instant.replaying {
                assert!(!pressed, "the replay ended before it started over");
                continue;
            }
            if !pressed && g.phase == Phase::Rally && g.shots >= 1 {
                assert!(instant_replay::restartable(g, false), "△ wouldn't start it over");
                app.world_mut().resource_mut::<Pads>().slots[0].shot = Some(hst_sim::shot::kind::LOB);
                pressed = true;
            } else if pressed && g.instant.replays == 2 {
                first = rc.shot.as_ref().map(|s| s.number);
                assert_eq!((rc.replay, g.instant.asked, g.instant.ticks), (1, 1, 0), "not the next replay from its serve");
                break;
            }
        }
        let lists = &app.world().resource::<ReplayCamera>().picks.lists;
        let pair = lists.tracking[1];
        assert_eq!(first, Some(if pair[1] == 0 { pair[0] } else { pair[1] }), "not the second replay's tracking shot");
    }

    /// B995: a replay's eye stays above the ground under it: the court plane on a disc court, a court mod's
    /// low flat pieces (a layer of leaves 4 cm over its court) where it has them; higher eyes stay put.
    #[test]
    fn the_replay_eye_stays_above_the_ground() {
        let disc = ReplayFloor::default();
        let mut eye = [1.0, 0.3, 2.0];
        disc.lift(&mut eye);
        assert_eq!(eye, [1.0, -CLEAR, 2.0], "under the disc court");
        let leaves = ReplayFloor(vec![[Vec3::new(-6.0, -0.04, -13.0), Vec3::new(6.0, -0.04, -13.0), Vec3::new(6.0, -0.04, 13.0)]]);
        let mut low = [3.0, -0.01, 0.0];
        leaves.lift(&mut low);
        assert!((low[1] + 0.04 + CLEAR).abs() < 1e-6, "under the leaves: {low:?}");
        let mut beside = [-3.0, -0.01, 0.0];
        leaves.lift(&mut beside);
        assert_eq!(beside[1], -0.01, "lifted where there are no leaves");
        let mut high = [3.0, -1.5, 0.0];
        leaves.lift(&mut high);
        assert_eq!(high[1], -1.5);
    }

    /// B366: the frames come from the clip drawn: a stock player's gameplay clip as before, a mod's own clip on its own
    /// clock (a team reaction here: the won/lost ones also turn, `cutaway::bone`).
    #[test]
    fn frames_follow_the_drawn_clip() {
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let (mut a, mut b, mut c, mut d) = (Assets::default(), Assets::default(), Assets::default(), Assets::default());
        let mut data = character::load_disc(&mut iso, 6, 0, &mut a, &mut b, &mut c, &mut d).unwrap();
        let mut p = Player { hand: 1.0, ..default() };
        p.body.face.dir = [0.6, 0.0, 0.8, 0.0];
        let pos = [1.0, 0.0, 2.0, 1.0];
        let mut m = character::Motion::default();
        m.set(0x30, 1.0, false, None, 0);
        (m.clock.sampled, m.drawn.sampled) = (5.0, 9.0);
        let head = |data: &character::CharacterData, m: &character::Motion| super::drawn_bone(&p, data, m, pos, "Bip01Head").unwrap();
        assert_eq!(head(&data, &m), cutaway::bone(&p, &data, 0x30, 0, 5.0, pos, "Bip01Head").unwrap(), "stock frames changed");
        data.visual.insert(0x30, data.motions[&0x10].clone());
        assert_eq!(head(&data, &m), cutaway::bone(&p, &data, 0x10, 0, 9.0, pos, "Bip01Head").unwrap(), "not the drawn clip");
    }

    /// B990: as measured on the original (the camera's shot set by hand at a replayed smash): shots 6..10 throw the
    /// smash burst full size, every other shot (5, 11, a stroke shot, the close-ups 0x56/0x59) the smaller one.
    #[test]
    fn only_the_wide_tracking_shots_throw_a_full_size_smash() {
        let shots = vec![hst_data::exe::CameraShot { record: vec![0; 0x80], script: vec![] }; hst_data::exe::CAMERA_SHOTS];
        let lists = hst_data::exe::ReplayCameras {
            by_type: Default::default(),
            tracking: [[6, 0]; 5],
            end: [[0; 3]; 2],
            serve: [0; 3],
            windows: [(0, 0); 9],
        };
        let mut rc = ReplayCamera::new(shots, lists);
        assert!(!rc.full_size_smash(), "no replay shot on");
        for n in [5u8, 6, 8, 9, 10, 0xb, 0x53, 0x56, 0x59] {
            rc.start(n, false);
            rc.on = true;
            assert_eq!(rc.full_size_smash(), (6..=10).contains(&n), "shot {n:#x}");
        }
    }
}

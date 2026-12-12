//! Characters: a skeleton, skinned meshes and motions, independent of where they come from. [`load_disc`] builds
//! one from the game's files on the user's disc (`PC/PCnnCcc.XB` model and racket, `PCANI/PCnnANI.XB` motions);
//! a custom character only has to fill the same [`CharacterData`]: joints named like the 3ds Max Biped skeleton
//! the game uses (`Bip01Pelvis`, `Bip01RHand`, …, plus `Racket` where the racket sits) and clips keyed by the
//! game's motion numbers ([`hst_data::ani::MOTIONS`]). Built in game space (Y down, feet at the origin).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use hst_data::{ani, iso::Iso, mdl, mor, mtl, xb::Archive};
use hst_sim::pose::{arm_table, ArmTable, Clip, Path, Skeleton};
use hst_sim::motion::{Clock, Fade};

pub mod face_warp;

/// Where the loaders put their assets: the world's `Assets`, or a [`Staged`] set built off the main thread.
pub trait Store<A: Asset> {
    fn add(&mut self, asset: A) -> Handle<A>;
    fn get_mut(&mut self, id: impl Into<AssetId<A>>) -> Option<&mut A>;
}

impl<A: Asset> Store<A> for Assets<A> {
    fn add(&mut self, asset: A) -> Handle<A> {
        Assets::add(self, asset)
    }
    fn get_mut(&mut self, id: impl Into<AssetId<A>>) -> Option<&mut A> {
        Assets::get_mut(self, id).map(|a| a.into_inner())
    }
}

impl<A: Asset> Store<A> for ResMut<'_, Assets<A>> {
    fn add(&mut self, asset: A) -> Handle<A> {
        Assets::add(self, asset)
    }
    fn get_mut(&mut self, id: impl Into<AssetId<A>>) -> Option<&mut A> {
        Assets::get_mut(self, id).map(|a| a.into_inner())
    }
}

/// Assets made on another thread under handles reserved from the world's `Assets`; [`Staged::insert`] moves them
/// in on the main thread.
pub struct Staged<A: Asset> {
    provider: bevy::asset::AssetHandleProvider,
    items: Vec<(Handle<A>, A)>,
}

impl<A: Asset> Staged<A> {
    pub fn new(provider: bevy::asset::AssetHandleProvider) -> Self {
        Staged { provider, items: Vec::new() }
    }
    pub fn insert(self, assets: &mut Assets<A>) {
        for (h, a) in self.items {
            let _ = assets.insert(&h, a);
        }
    }
}

impl<A: Asset> Store<A> for Staged<A> {
    fn add(&mut self, asset: A) -> Handle<A> {
        let h = self.provider.reserve_handle().typed::<A>();
        self.items.push((h.clone(), asset));
        h
    }
    fn get_mut(&mut self, id: impl Into<AssetId<A>>) -> Option<&mut A> {
        let id = id.into();
        self.items.iter_mut().find(|(h, _)| h.id() == id).map(|(_, a)| a)
    }
}

/// One joint of the skeleton.
pub struct Joint {
    pub name: String,
    pub parent: Option<usize>,
    /// Local placement at rest.
    pub rest: Transform,
    /// Model space → joint space in the bind pose.
    pub inverse_bind: Mat4,
}

pub struct CharacterData {
    pub joints: Vec<Joint>,
    /// Skinned body parts.
    /// Skinned parts; `true` where the mesh carries the face morph targets.
    pub parts: Vec<(Handle<Mesh>, Handle<StandardMaterial>, bool)>,
    /// Rigid parts carried by the `Racket` joint.
    pub racket: Vec<(Handle<Mesh>, Handle<StandardMaterial>)>,
    /// Motions by the game's motion number, bound to the skeleton (the game's sampler, `hst_sim::pose`).
    pub motions: HashMap<usize, Clip>,
    /// Root paths of the motions that carry the player, by motion number: the post-point reactions (`gu_set` from
    /// the character's own `*_gu_set_dummy`, the team reactions co03–co05 from their shared dummies) and the
    /// dive (`receive_f` from `*_receive_f_dummy`); the serve's and smash's jump heights (0x25 from
    /// `*_serve_t_dummy`, 0x1f from `*_s_n_dummy`).
    pub paths: HashMap<usize, Path>,
    /// Per part (as `parts`): its own skin, the joints its vertices use ([`part_skins`]).
    pub binds: Vec<PartSkin>,
    /// Per motion number (0..48): the forward row (x, z) of `Bip01Pelvis`'s model matrix at the motion's first
    /// frame — what the game's body turn compares (`hst_sim::player::turn`).
    pub pelvis: Vec<[f32; 2]>,
    /// The arm table (strokes 0x10–0x19 and volleys 0x1a/0x1b at frame 8) the contact solve reaches from.
    pub arm: Option<Arc<ArmTable>>,
    /// Face morph targets of the skinned parts by name (`MorphWeights` on the rig root, one weight per target).
    pub morph_names: Vec<String>,
    /// How far each of those parts the lips at full weight (a mod's, measured as it loads; empty on the disc's).
    pub mouth_open: Vec<f32>,
    /// Faces by motion number (`.MOR` and `.UVA`, `hst_sim::face`).
    pub faces: HashMap<usize, Face>,
    /// Per part (as `parts`): the nodes its packets' palettes hold (a `.UVA` track binds by node) and whether its
    /// texture coordinates are stored swapped (`mdl::Packet::uv_swap`). A mod's eye materials (standard §4c) hold
    /// [`EYES`].
    pub part_nodes: Vec<(Vec<usize>, bool)>,
    /// The ball's track through the serve stance (0x20; `*_serve_ad00_ball`).
    pub stance_ball: Option<Path>,
    /// The model's skeleton in the game's terms (bone-attached points such as the held serve ball).
    pub skeleton: Skeleton,
    /// The costume's noise deformers (`.NOI`), if it sways.
    pub noise: Option<Arc<crate::noise::Costume>>,
    /// Each part's material as the GS draws it (one, or two for TEST mode 20..29), VU1-lit: `shade` swaps them in,
    /// per rig.
    pub gs: HashMap<AssetId<StandardMaterial>, Vec<crate::gs::GsMaterial>>,
    /// A mod's texture face (standard §4b), if it swaps whole-face textures instead of morphing.
    pub texture_face: Option<TextureFace>,
    /// A mod's own clips (standard §6 `motions`), by motion number, drawn in place of `motions`' but never read by
    /// gameplay: each plays at its own length on `Motion::drawn`, so timing, events and the sim stay the donor's.
    pub visual: HashMap<usize, Clip>,
    /// A mod's further takes of a motion (`re_gu.1`, `re_gu.2`, …: M130), drawn in turn with `visual`'s as the motion
    /// restarts ([`drawn_take`](Self::drawn_take)); looks only, as `visual`.
    pub takes: HashMap<usize, Vec<Clip>>,
    /// A mod's clips' own faces, by motion and take (0 the `visual` clip, k its k-th take): drawn with the clip on its
    /// clock in place of the donor's face ([`drawn_face`](Self::drawn_face)).
    pub own_faces: HashMap<(usize, usize), Face>,
    /// A mod's clips drawn without the racket, by motion and take as `own_faces` (`extras.racket: false`: the racket
    /// would go through the body in a move made without one); [`racket_shown`] hides it while one plays.
    pub racketless: HashSet<(usize, usize)>,
    /// A mod's clips that sit on a seat of their own, by motion and take as `own_faces` (`extras.seat`): its meshes in
    /// the character's root space, popped in and out with the clip ([`seats`]).
    pub seats: HashMap<(usize, usize), Vec<(Handle<Mesh>, Handle<StandardMaterial>)>>,
    /// A mod's clips that speak a voice line of their own, by motion and take as `own_faces` (`extras.voice`): the key
    /// of the motion's reaction program its reaction and emote lines play while that clip is drawn
    /// ([`drawn_voice`](Self::drawn_voice)).
    pub take_voices: HashMap<(usize, usize), u8>,
    /// A mod's feet, set down where the donor's are (B543, looks only): see [`Feet`].
    pub feet: Option<Feet>,
    /// A mod's off-hand grip (looks only): see [`Grip`].
    pub grip: Option<Grip>,
    /// B556: an online mod: the cameras frame it on its gameplay clips ([`framed`](Self::framed)), as every peer has
    /// them, whether or not it has the looks (`visual` differs, and the camera decides the match's draws).
    pub frame_gameplay: bool,
    /// An online mod's emotes: how long each of their own clips runs in ticks, from the owner's wire
    /// ([`emote_ticks`](Self::emote_ticks)).
    pub emote_ticks: HashMap<usize, Vec<u32>>,
    /// B596: a mod's own voice takes, how many it has of each program (`mods::voice_takes`; online the owner's wire),
    /// that its emotes cycle over; empty for a disc character.
    pub voice_takes: HashMap<u8, u8>,
    /// How many times its disc body's size it is drawn (a disc-body mod's §6 `scale`, M11); 1 for every other.
    pub size: f32,
    /// The share of each thigh's animated roll its skin keeps (`hst_sim::pose::thigh_twist`, B676b): the disc body's
    /// by character and costume, 1 (drawn as animated) for every other.
    pub thigh_twist: f32,
}

/// A mod's off hand on its racket (looks only). The donor's clips turn the costume's own bones, so on longer or
/// shorter arms the hand that cradles the racket's head lands behind its strings or off it. While the donor's hand is
/// on the racket above the handle (the head's rim, the throat), the arm is bent so the hand sits where the donor's
/// would under the same rotations, turned as the donor's is.
#[derive(Clone, Debug)]
pub struct Grip {
    /// Per joint of the costume, the donor's rest translation of that name (the costume's own where it has none).
    pub bones: Vec<Vec3>,
    /// The bottom of the head's rim and the tip along the Racket joint's y: the disc rackets' (all one shape), then
    /// the costume's. A donor's hand on the disc racket goes to the same place on this one: the throat stretched to
    /// its rim, the head to its tip (a long-headed racket's rim sits far lower).
    pub rim: [f32; 2],
    pub tip: [f32; 2],
    /// The middle of the costume's racket handle across the joint's x and z (a mod's racket may sit off the joint's
    /// axis, in its own palm): a clip that turns the racket in the hand (the twirl) turns it about this.
    pub handle: Vec3,
}

impl Grip {
    /// Where a donor's hand at `at` on the disc racket goes on this one (in the Racket joint's frame).
    fn on_racket(&self, at: Vec3) -> Vec3 {
        let ([r0, r1], [t0, t1]) = (self.rim, self.tip);
        let y = if at.y <= THROAT.y {
            at.y
        } else if at.y <= r0 {
            THROAT.y + (at.y - THROAT.y) * (r1 - THROAT.y) / (r0 - THROAT.y)
        } else {
            r1 + (at.y - r0) * (t1 - r1) / (t0 - r0)
        };
        Vec3::new(at.x, y, at.z) + self.handle
    }
}

/// A mod's feet against its donor's (B543, looks only). The donor's clips bind to the costume's own bone lengths
/// (`ClipTrack::scale`) and hips, so a costume whose legs are long or short for its Bip01 height stands in the court
/// or above it. Through each clip the root moves by one steady amount ([`Feet::steady`]: per frame, a walk bobbed),
/// then each leg bends so its foot meets the height the donor's foot has under the same rotations ([`Feet::plant`]).
#[derive(Clone, Debug)]
pub struct Feet {
    /// `Bip01`, the skeleton's root.
    pub root: usize,
    /// Per joint of the costume, the donor's joint of that name: its rest rotation and translation, and its bone
    /// over the costume's (what a keyed position scales by).
    pub donor: Vec<Option<(Quat, Vec3, f32)>>,
    /// Per foot: `Bip01?Foot`, then the heel (in the foot's frame) and toe (in the toe's: it bends at push-off) on
    /// the ground at rest, the costume's (its lowest vertices, `mods::level_feet`, and its toe's tip, which digs in
    /// at push-off) and the donor's.
    pub feet: [(usize, [Vec3; 3], [Vec3; 2]); 2],
    /// Per foot its `Bip01?Toe0`.
    pub toes: [usize; 2],
    /// Per foot its thigh and calf, when the leg is thigh → calf → foot (else that foot isn't bent to the ground).
    pub legs: [Option<(usize, usize)>; 2],
    /// Per joint, the foot (0 left, 1 right) whose subtree it is in.
    pub sides: Vec<Option<usize>>,
    /// Per foot, the ankle (bind space) and the turn about it that `mods::level_feet` took out of its binds (the
    /// donor's bind frame, then the sole laid flat): a mod's own clips key the foot in the costume's own frame, so
    /// [`Feet::unturn`] puts it back while one draws.
    pub turn: [(Vec3, Quat); 2],
}

/// One foot's chain worked out by [`Feet::chains`]: the costume's foot (position, rotation) in the drawn pose, and
/// the lowest of its sole and of the donor's (game y, down).
pub(crate) struct Chain {
    at: Vec3,
    turn: Quat,
    low: f32,
    /// The costume's toe tip.
    tip: f32,
    pub(crate) donor: f32,
    /// The donor's foot's and toe's turns.
    pub(crate) donor_turn: [Quat; 2],
}

impl Feet {
    /// Each foot's [`Chain`] in the drawn pose `local` of `clip`; None for the costume's own clips (bound unscaled).
    pub(crate) fn chains(&self, joints: &[Joint], clip: &Clip, local: &[(Quat, Vec3)]) -> Option<[Chain; 2]> {
        if Feet::own(clip) {
            return None;
        }
        // per joint whether the clip keys its rotation and its position
        let mut keyed = vec![(false, false); joints.len()];
        for (k, t) in clip.tracks.iter().enumerate() {
            if let Some(o) = keyed.get_mut(t.node) {
                let (r, p) = clip.keys(k);
                *o = (r > 0, p > 0);
            }
        }
        let donor_of = |j: usize, (r, t): (Quat, Vec3)| match self.donor[j] {
            Some((rest, at, bone)) => (if keyed[j].0 { r } else { rest }, if keyed[j].1 { t * bone } else { at }),
            None => (r, t),
        };
        Some(std::array::from_fn(|i| {
            let ((f, sole, theirs), toe) = (self.feet[i], self.toes[i]);
            let mut chain = vec![f];
            while let Some(u) = joints[*chain.last().unwrap()].parent {
                chain.push(u);
            }
            let (mut q, mut p, mut dq, mut dp) = (Quat::IDENTITY, Vec3::ZERO, Quat::IDENTITY, Vec3::ZERO);
            for &j in chain.iter().rev() {
                let (r, t) = local[j];
                p += q * t;
                q *= r;
                let (rd, td) = donor_of(j, (r, t));
                dp += dq * td;
                dq *= rd;
            }
            let (tp, tq) = (p + q * local[toe].1, q * local[toe].0);
            let (rd, td) = donor_of(toe, local[toe]);
            let (dtp, dtq) = (dp + dq * td, dq * rd);
            let low = (p + q * sole[0]).y.max((tp + tq * sole[1]).y);
            let tip = (tp + tq * sole[2]).y;
            let donor = (dp + dq * theirs[0]).y.max((dtp + dtq * theirs[1]).y);
            Chain { at: p, turn: q, low, tip, donor, donor_turn: [dq, dtq] }
        }))
    }

    /// Undo `u` (0 none, 1 all) of the binds' turn in the drawn pose `local`, for a mod's own clip (B563): each
    /// foot joint drawn turned by its bind's conjugate of the turn back, so its skinning is the unturned bind's.
    pub fn unturn(&self, joints: &[Joint], local: &mut [(Quat, Vec3)], u: f32) {
        if u <= 0.0 {
            return;
        }
        // per joint in a foot: inverse_bind · turn⁻ᵘ · inverse_bind⁻¹ (in its own frame)
        let fix = |j: usize| -> Option<Mat4> {
            let (a, q) = self.turn[self.sides.get(j).copied().flatten()?];
            let back = Mat4::from_translation(a) * Mat4::from_quat(Quat::IDENTITY.slerp(q, u)) * Mat4::from_translation(-a);
            let ib = joints[j].inverse_bind;
            Some(ib * back * ib.inverse())
        };
        let fixes: Vec<Option<Mat4>> = (0..joints.len().min(local.len())).map(fix).collect();
        for (j, f) in fixes.iter().enumerate() {
            let Some(f) = f else { continue };
            let (r, t) = local[j];
            let mut m = Mat4::from_scale_rotation_translation(joints[j].rest.scale, r, t) * *f;
            if let Some(p) = joints[j].parent.and_then(|p| fixes[p]) {
                m = p.inverse() * m;
            }
            let (_, r, t) = m.to_scale_rotation_translation();
            local[j] = (r.normalize(), t);
        }
    }

    /// Test only: per foot the donor's sole low and the costume's in pose `local`, whatever the clip.
    #[cfg(test)]
    pub(crate) fn chains_any(&self, joints: &[Joint], clip: &Clip, local: &[(Quat, Vec3)]) -> [(f32, f32); 2] {
        let mut c = clip.clone();
        c.tracks.iter_mut().for_each(|t| t.scale = 0.5);
        self.chains(joints, &c, local).unwrap().map(|c| (c.donor, c.low))
    }

    /// Whether `clip` is the costume's own (bound unscaled), not its donor's.
    pub fn own(clip: &Clip) -> bool {
        clip.tracks.iter().all(|t| t.scale == 1.0)
    }

    /// How far to move the root down (game y) in the drawn pose `local` of `clip` for the lower foot to meet the
    /// donor's lower foot; 0 for the costume's own clips.
    pub fn lift(&self, joints: &[Joint], clip: &Clip, local: &[(Quat, Vec3)]) -> f32 {
        self.chains(joints, clip, local).map_or(0.0, |c| c[0].donor.max(c[1].donor) - c[0].low.max(c[1].low))
    }

    /// The most [`Feet::lift`] over 16 poses through `clip`: what `animate` moves the root by all through it, so the
    /// body keeps the donor's bob, and low enough that [`Feet::plant`] can reach the ground with either leg (at the
    /// mean, a leg too short for the frame stood straight with its foot in the air).
    /// Only frames with a donor's foot on the ground count (in a dash's stride both are up, and a lifted foot's
    /// height says nothing about the hips: the root sank and the swing foot dragged).
    pub fn steady(&self, data: &CharacterData, clip: &Clip) -> f32 {
        let mut pose = Vec::new();
        let lifts: Vec<(f32, f32)> = (0..16)
            .filter_map(|i| {
                pose_at(&data.joints, clip, clip.length * i as f32 / 16.0, &mut pose);
                let c = self.chains(&data.joints, clip, &pose)?;
                let (donor, low) = (c[0].donor.max(c[1].donor), c[0].low.max(c[1].low));
                Some((donor, donor - low))
            })
            .collect();
        let down = lifts.iter().filter(|l| l.0 > -0.04).map(|l| l.1).fold(f32::MIN, f32::max);
        if down > f32::MIN { down } else { lifts.iter().map(|l| l.1).sum::<f32>() / lifts.len().max(1) as f32 }
    }

    /// Moves the root of the drawn pose `local` down by `lift` ([`Feet::steady`]'s), then bends each leg so its
    /// foot is as high as the donor's, the foot keeping its turn: a two-bone IK in the knee's own plane.
    pub fn plant(&self, joints: &[Joint], clip: &Clip, local: &mut [(Quat, Vec3)], lift: f32) {
        // the donor's feet from the pose before the root moves (Bip01's keyed position feeds the donor's own)
        let chains = self.chains(joints, clip, local);
        local[self.root].1.y += lift;
        let Some(chains) = chains else { return };
        for (c, leg) in chains.iter().zip(self.legs) {
            let Some((thigh, calf)) = leg else { continue };
            // heel and ball as high as the donor's, the toe tip never under the ground or the donor's foot (y down)
            let dy = c.donor - c.low - lift;
            let dy = dy.min(c.donor.max(0.0) - c.tip - lift);
            if dy.abs() < 1e-4 {
                continue;
            }
            // the thigh's parent in the world, then the hip, knee and ankle
            let mut up = (Quat::IDENTITY, Vec3::ZERO);
            let mut chain = Vec::new();
            let mut j = joints[thigh].parent;
            while let Some(u) = j {
                chain.push(u);
                j = joints[u].parent;
            }
            for &u in chain.iter().rev() {
                up = (up.0 * local[u].0, up.1 + up.0 * local[u].1);
            }
            let hip = up.1 + up.0 * local[thigh].1;
            let tq = up.0 * local[thigh].0;
            let knee = hip + tq * local[calf].1;
            let cq = tq * local[calf].0;
            let ankle = c.at + Vec3::Y * lift;
            let target = ankle + Vec3::Y * dy;
            let (a, b) = ((knee - hip).length(), (ankle - knee).length());
            let d = (target - hip).length().clamp((a - b).abs() + 1e-4, a + b - 1e-4);
            let dir = (target - hip).normalize_or_zero();
            // the knee stays on its side of the hip → target line
            let side = (knee - hip).reject_from_normalized(dir);
            let Some(side) = side.try_normalize().or_else(|| (knee - hip).cross(ankle - hip).cross(dir).try_normalize()) else { continue };
            let cos = ((a * a + d * d - b * b) / (2.0 * a * d)).clamp(-1.0, 1.0);
            let knee2 = hip + a * (cos * dir + (1.0 - cos * cos).sqrt() * side);
            let r1 = Quat::from_rotation_arc((knee - hip).normalize(), (knee2 - hip).normalize());
            let r2 = Quat::from_rotation_arc((r1 * (ankle - knee)).normalize(), (hip + dir * d - knee2).normalize());
            let (tq2, cq2) = (r1 * tq, r2 * r1 * cq);
            local[thigh].0 = (up.0.inverse() * tq2).normalize();
            local[calf].0 = (tq2.inverse() * cq2).normalize();
            let foot = self.feet.iter().find(|f| joints[f.0].parent == Some(calf)).map(|f| f.0);
            if let Some(f) = foot {
                local[f].0 = (cq2.inverse() * c.turn).normalize();
            }
        }
    }
}

/// Disc character `n`'s body model (costume 0; every costume shares the skeleton).
pub fn disc_body(iso: &mut Iso, n: usize) -> Result<mdl::Model, String> {
    let data = iso.read(&format!("PC/PC{n:02}C00.XB")).map_err(|e| e.to_string())?;
    let arc = Archive::parse(&data).map_err(|e| e.0)?;
    let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("_c00.mdl")).ok_or("no body model")?;
    mdl::parse(&arc.read(e).map_err(|e| e.0)?).map_err(|e| e.0)
}

/// A texture face (standard §4b): the face materials show the strongest channel's whole-face texture once it is at
/// half strength or more, else the neutral one (the donor holds its stance and stroke faces at exactly half). Each texture as (sRGB for a `StandardMaterial`, raw for the GS draws).
pub struct TextureFace {
    pub neutral: (Handle<Image>, Handle<Image>),
    /// Per channel: its weight in the rig's `MorphWeights` (the donor's `.MOR` tracks drive it) and its texture.
    pub channels: Vec<(usize, (Handle<Image>, Handle<Image>))>,
    /// Which of `channels` is the blink (`blink_eye`), if the face has one.
    pub blink: Option<usize>,
}

/// The shortest a texture face holds a face before it swaps again, in seconds: two frames of the PSP sources' 30 Hz
/// face tracks, their shortest blink (B614). HST's own blink is above half for only three 60 Hz frames, and its
/// stance faces change with every step, which flickered on a whole-face texture.
const FACE_HOLD: f32 = 2.0 / 30.0;

/// No new blink starts within this many seconds of the last one's start: the sources' closest pair of blinks (Get a
/// Grip's stroke recoveries, 0.83 s apart). HST restarts the stance's blink whenever a stance motion starts, i.e.
/// after every stop and turn of a rally; a morph blink there is a faint flutter, a texture one shuts the eyes (B614).
const BLINK_GAP: f32 = 0.8;

/// What a texture face shows (a channel of [`TextureFace::channels`], or neutral) and since when, and when its last
/// blink started (seconds of virtual time).
#[derive(Clone, Copy, Default)]
pub struct FaceShown {
    channel: Option<usize>,
    since: Option<f32>,
    blink: Option<f32>,
}

impl TextureFace {
    /// The texture shown at weights `w`: the first strongest channel at 0.5 or more, else neutral.
    pub fn pick(&self, w: &[f32]) -> &(Handle<Image>, Handle<Image>) {
        strongest(self.channels.iter().map(|c| c.0), w).map_or(&self.neutral, |k| &self.channels[k].1)
    }

    /// The texture shown at weights `w` at time `now`, as [`Self::pick`] but paced: a face, once shown, stays for at
    /// least [`FACE_HOLD`], and a blink that starts within [`BLINK_GAP`] of the last one's start is skipped (the next
    /// strongest channel shows instead). `shown` carries this between frames.
    pub fn show(&self, w: &[f32], shown: &mut FaceShown, now: f32) -> &(Handle<Image>, Handle<Image>) {
        let blinking = shown.channel.is_some() && shown.channel == self.blink;
        let may_blink = blinking || shown.blink.is_none_or(|b| now - b >= BLINK_GAP);
        // a skipped blink reads past the weights, i.e. 0
        let want = strongest(self.channels.iter().enumerate().map(|(k, c)| if !may_blink && Some(k) == self.blink { usize::MAX } else { c.0 }), w);
        if want != shown.channel && shown.since.is_none_or(|t| now - t >= FACE_HOLD) {
            if want.is_some() && want == self.blink {
                shown.blink = Some(now);
            }
            *shown = FaceShown { channel: want, since: Some(now), ..*shown };
        }
        shown.channel.map_or(&self.neutral, |k| &self.channels[k].1)
    }

    fn holds(&self, h: &Handle<Image>) -> bool {
        std::iter::once(&self.neutral).chain(self.channels.iter().map(|c| &c.1)).any(|t| t.0 == *h || t.1 == *h)
    }
}

/// Of the channels (by weight index), the first strongest one at 0.5 or more.
fn strongest(channels: impl Iterator<Item = usize>, w: &[f32]) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (k, t) in channels.enumerate() {
        let x = w.get(t).copied().unwrap_or(0.0);
        if x >= 0.5 && best.is_none_or(|b| x > b.1) {
            best = Some((k, x));
        }
    }
    best.map(|b| b.0)
}

/// Swap every texture-face rig's face texture to the one its weights pick (after `animate` sets them).
pub fn texture_faces(
    rigs: Query<(Entity, &Rig, &bevy::mesh::morph::MorphWeights, &Children)>,
    parts: Query<AnyOf<(&MeshMaterial3d<StandardMaterial>, &MeshMaterial3d<crate::gs::GsMaterial>)>>,
    mut std_materials: ResMut<Assets<StandardMaterial>>,
    mut gs: ResMut<Assets<crate::gs::GsMaterial>>,
    time: Res<Time>,
    mut shown: Local<HashMap<Entity, FaceShown>>,
    mut images: ResMut<Assets<Image>>,
    mut warped: Local<HashMap<Entity, (Handle<Image>, Handle<Image>, Vec<f32>)>>,
) {
    shown.retain(|e, _| rigs.contains(*e));
    warped.retain(|e, _| rigs.contains(*e));
    let mut held = Vec::new();
    for (e, rig, w, children) in &rigs {
        let Some(face) = &rig.data.texture_face else { continue };
        let w = face_warp::force(&rig.data.morph_names, w.weights(), &mut held);
        let (srgb, raw) = match face_warp::warp() {
            Some(warp) => warp_face(warp, face, &rig.data.morph_names, w, warped.entry(e).or_default(), &mut images),
            None => face.show(w, shown.entry(e).or_default(), time.elapsed_secs()).clone(),
        };
        let (srgb, raw) = (&srgb, &raw);
        let ours = |t: &Handle<Image>| face.holds(t) || warped.get(&e).is_some_and(|x| x.0 == *t || x.1 == *t);
        for (s, g) in parts.iter_many(children).flatten() {
            // only the face's draws carry a face texture; touch them only on a change
            if let Some(m) = s.filter(|m| std_materials.get(&m.0).and_then(|m| m.base_color_texture.as_ref()).is_some_and(|t| t != srgb && ours(t))) {
                std_materials.get_mut(&m.0).unwrap().base_color_texture = Some(srgb.clone());
            }
            if let Some(m) = g.filter(|m| gs.get(&m.0).and_then(|m| m.texture.as_ref()).is_some_and(|t| t != raw && ours(t))) {
                gs.get_mut(&m.0).unwrap().texture = Some(raw.clone());
            }
        }
    }
}

/// B974 (debug, `HST_FACE_WARP`): the rig's warp-face textures (sRGB, raw), redrawn when its channel weights change.
fn warp_face(warp: &face_warp::Warp, face: &TextureFace, names: &[String], w: &[f32], rig: &mut (Handle<Image>, Handle<Image>, Vec<f32>), images: &mut Assets<Image>) -> (Handle<Image>, Handle<Image>) {
    let now: Vec<f32> = face.channels.iter().map(|c| w.get(c.0).copied().unwrap_or(0.0)).collect();
    if rig.0 == Handle::default() || rig.2 != now {
        let px = warp.draw(face.channels.iter().zip(&now).filter_map(|(c, x)| Some((names.get(c.0)?.as_str(), *x))));
        let size = bevy::render::render_resource::Extent3d { width: warp.width, height: warp.height, depth_or_array_layers: 1 };
        let sampler = bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor { address_mode_u: bevy::image::ImageAddressMode::Repeat, address_mode_v: bevy::image::ImageAddressMode::Repeat, ..bevy::image::ImageSamplerDescriptor::linear() });
        let image = |format| {
            let mut i = Image::new(size, bevy::render::render_resource::TextureDimension::D2, px.clone(), format, RenderAssetUsages::RENDER_WORLD);
            i.sampler = sampler.clone();
            i
        };
        let (srgb, raw) = (image(bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb), image(bevy::render::render_resource::TextureFormat::Rgba8Unorm));
        if rig.0 == Handle::default() {
            *rig = (images.add(srgb), images.add(raw), now);
        } else {
            _ = images.insert(&rig.0, srgb);
            _ = images.insert(&rig.1, raw);
            rig.2 = now;
        }
    }
    (rig.0.clone(), rig.1.clone())
}

/// A motion's face: per bound track its morph target, ticks and weights, and the face clock's length; its `.UVA`
/// (texture offsets): per track the skeleton node it binds, ticks and (x, y) values, and the UV clock's length (the
/// last key over every track of the file, bound or not).
#[derive(Default)]
pub struct Face {
    pub tracks: Vec<(usize, Vec<i32>, Vec<[f32; 4]>)>,
    pub length: f32,
    pub uv: Vec<(usize, Vec<i32>, Vec<[f32; 4]>)>,
    pub uv_length: f32,
    /// The `.UVA` tracks whose node the skeleton lacks, by name (they never play on a disc character; a mod's eye
    /// materials take those its donor's model has, as [`EYES`]).
    pub uv_unbound: Vec<(String, Vec<i32>, Vec<[f32; 4]>)>,
}

impl Face {
    /// Each bound track's weight at `t` (ticks) into the morph weights `w` (unbound targets untouched); where several
    /// tracks bind one target (a mod's channel standing in for donor tracks it lacks) the strongest shows.
    pub fn weights(&self, t: f32, w: &mut [f32]) {
        for (k, (target, ticks, values)) in self.tracks.iter().enumerate() {
            let v = hst_sim::face::sample(ticks, values, t, &mut 0, false)[0];
            w[*target] = if self.tracks[..k].iter().any(|e| e.0 == *target) { w[*target].max(v) } else { v };
        }
    }

    /// Whether any of `targets` changes by a third or more through the face (a mouth that moves, not one held
    /// still).
    pub fn moves(&self, targets: &[usize]) -> bool {
        self.tracks.iter().filter(|t| targets.contains(&t.0)).any(|(_, _, v)| {
            let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x[0]), hi.max(x[0])));
            hi - lo >= 0.3
        })
    }
}

/// The node a mod's eye materials hold in `part_nodes`, and its donor's eye tracks bind to (standard §4c).
pub const EYES: usize = usize::MAX;

/// A motion's face from its `.MOR` and `.UVA` files (`None` without either): MOR tracks bind by `target`, UVA
/// tracks to the skeleton node of their name (the game's node binding; unmatched tracks never play).
pub fn face(m: Option<Vec<u8>>, u: Option<Vec<u8>>, skeleton: &Skeleton, target: &impl Fn(&str) -> Option<usize>) -> Option<Face> {
    face_counted(m, u, skeleton, target, &|t| target(t).is_some())
}

/// [`face`] with the face clock's length over the tracks `counts` names, bound or not (a mod's: those its donor's
/// own model binds, so its faces keep the donor's timing whatever channels it lacks).
pub fn face_counted(m: Option<Vec<u8>>, u: Option<Vec<u8>>, skeleton: &Skeleton, target: &impl Fn(&str) -> Option<usize>, counts: &impl Fn(&str) -> bool) -> Option<Face> {
    let (mor, uva) = (m.and_then(|d| mor::parse(&d, 1).ok()), u.and_then(|d| mor::parse(&d, 4).ok()));
    if mor.is_none() && uva.is_none() {
        return None;
    }
    let mut f = Face::default();
    if let Some(t) = mor {
        f.length = hst_sim::face::length(t.tracks.iter().filter(|tr| counts(&tr.name)).map(|tr| &tr.ticks[..]), t.ticks_per_frame);
        f.tracks = t.tracks.into_iter().filter_map(|tr| Some((target(&tr.name)?, tr.ticks, tr.values))).collect();
    }
    if let Some(t) = uva {
        f.uv_length = hst_sim::face::length(t.tracks.iter().map(|t| &t.ticks[..]), t.ticks_per_frame);
        for tr in t.tracks {
            match skeleton.names.iter().position(|n| *n == tr.name) {
                Some(n) => f.uv.push((n, tr.ticks, tr.values)),
                None => f.uv_unbound.push((tr.name, tr.ticks, tr.values)),
            }
        }
    }
    Some(f)
}

/// Which of `n` takes a motion started by the `sets`-th motion set draws (M130): the count scrambled, so takes
/// don't follow the order the match happens to set motions in.
pub fn take(sets: u32, n: usize) -> usize {
    (sets.wrapping_mul(0x9e37_79b9) >> 16) as usize % n.max(1)
}

impl CharacterData {
    /// The morph target a `.MOR` track binds: the same name (disc), else a mod's channel for it
    /// ([`crate::mods::face_target`]: the name after its object prefix, `face\x01joy_eye`, or the nearest expression).
    pub fn morph_target(&self, track: &str) -> Option<usize> {
        self.morph_names.iter().position(|n| n == track).or_else(|| crate::mods::face_target(&self.morph_names, track))
    }

    pub fn joint(&self, name: &str) -> Option<usize> {
        self.joints.iter().position(|j| j.name == name)
    }

    /// The clip drawn for motion `id`: the mod's own if it has one, else the gameplay clip.
    pub fn drawn(&self, id: usize) -> Option<&Clip> {
        self.visual.get(&id).or_else(|| self.motions.get(&id))
    }

    /// The clip drawn for motion `id` started by the `sets`-th motion set (`Motion::sets`): a mod with several takes
    /// of it (M130) draws one of them, picked from that count (no generator: the same on every peer and in a
    /// replay, and the rollback snapshot keeps the count), else [`drawn`](Self::drawn)'s.
    pub fn drawn_take(&self, id: usize, sets: u32) -> Option<&Clip> {
        match self.takes.get(&id).filter(|t| !t.is_empty()) {
            Some(more) => match take(sets, more.len() + 1) {
                0 => self.drawn(id),
                k => more.get(k - 1),
            },
            None => self.drawn(id),
        }
    }

    /// The mod's own face of the clip [`drawn_take`](Self::drawn_take) draws, if it has one.
    pub fn drawn_face(&self, id: usize, sets: u32) -> Option<&Face> {
        self.visual.contains_key(&id).then(|| self.own_faces.get(&(id, self.drawn_k(id, sets)))).flatten()
    }

    /// Whether the clip [`drawn_take`](Self::drawn_take) draws hides the racket.
    pub fn drawn_racketless(&self, id: usize, sets: u32) -> bool {
        self.visual.contains_key(&id) && self.racketless.contains(&(id, self.drawn_k(id, sets)))
    }

    /// The seat the clip [`drawn_take`](Self::drawn_take) draws sits on, if it has one (`seats`).
    pub fn drawn_seat(&self, id: usize, sets: u32) -> Option<&[(Handle<Mesh>, Handle<StandardMaterial>)]> {
        self.visual.contains_key(&id).then(|| self.seats.get(&(id, self.drawn_k(id, sets))).map(|s| &s[..])).flatten()
    }

    /// The voice key the clip [`drawn_take`](Self::drawn_take) draws speaks, if it has one (`take_voices`).
    pub fn drawn_voice(&self, id: usize, sets: u32) -> Option<u8> {
        self.visual.contains_key(&id).then(|| self.take_voices.get(&(id, self.drawn_k(id, sets))).copied()).flatten()
    }

    /// Which of motion `id`'s clips `drawn_take` draws: 0 the motion itself, k its k-th take.
    fn drawn_k(&self, id: usize, sets: u32) -> usize {
        self.takes.get(&id).filter(|t| !t.is_empty()).map_or(0, |t| take(sets, t.len() + 1))
    }

    /// How many ticks emote `id` started by the `sets`-th motion set holds the player: its own clip's until it stops
    /// moving (`mods::emote_ticks`), the same on every peer (online from the owner's wire, whether or not this one
    /// draws it); None for the donor's.
    pub fn emote_ticks(&self, id: usize, sets: u32) -> Option<u32> {
        self.emote_ticks.get(&id).filter(|t| !t.is_empty()).map(|t| t[take(sets, t.len())])
    }

    /// Whether `clip` is one of the mod's own (`visual` or `takes`).
    pub fn own(&self, clip: &Clip) -> bool {
        self.visual.values().chain(self.takes.values().flatten()).any(|v| std::ptr::eq(v, clip))
    }

    /// The turn about the vertical a mod's own post-point reaction (0x2c..0x2f) is drawn with: as far as the donor's
    /// reaction turns its root in all (its win turns to face the other way), from its first frame, so the turn is done
    /// before the cut-away (picked the tick the reaction starts) is on screen. Those reactions are made for the game's
    /// post-point shots, some of which (the over-the-shoulder ones) only see the face of a player turned that way; a
    /// mod's own clip that holds its root was shot from behind, and one that turns on its own (B1146) away from the
    /// shot, so the clip's own turn is taken off. None for other clips.
    pub fn reaction_turn(&self, id: usize, clip: &Clip) -> Option<Quat> {
        use hst_sim::motion::id::{LOST_GAME, WON};
        if !(WON as usize..=LOST_GAME as usize).contains(&id) || !self.own(clip) {
            return None;
        }
        let donor = self.motions.get(&id)?;
        // B1146: the clip's last frame faces where the donor's does (the shots frame the end of the reaction). A clip
        // that holds its root gets the donor's whole turn, as before; one that turns by itself (Sophie's lost game
        // turns her round at the hips, root held) only what's left, so it no longer ends with its back to the shot.
        // the head's facing, unless it is bowed over far enough to point back past the hips
        let facing = |c: &Clip| {
            let hips = self.end_facing(c, "Bip01Pelvis");
            let head = self.end_facing(c, "Bip01Head").filter(|h| hips.is_none_or(|p| (h - p).cos() > 0.0));
            (head, hips)
        };
        let (d, o) = (facing(donor), facing(clip));
        let left = match (d, o) {
            ((Some(d), _), (Some(o), _)) | ((_, Some(d)), (_, Some(o))) => d - o,
            _ => return None,
        };
        Some(Quat::from_rotation_y(left))
    }

    /// Where `clip`'s last frame faces, as an angle about the vertical in `reaction_turn`'s sense: `joint`'s facing
    /// axis on the ground (the head's, as the post-point shots aim by it, `hst_sim::cutaway::subject_frames`; the
    /// hips' when a head is bowed straight down), `None` when that axis stands upright.
    fn end_facing(&self, clip: &Clip, joint: &str) -> Option<f32> {
        let sk = &self.skeleton;
        let identity = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
        let locals = clip.locals(sk, clip.length);
        let n = sk.names.iter().position(|s| s == joint)?;
        let m = hst_sim::pose::node_world(sk, &locals, n, &identity);
        let (x, z) = (-m[2][0], -m[2][2]);
        (x.hypot(z) > 0.3).then(|| x.atan2(z))
    }

    /// The clip a camera frames motion `id` started by the `sets`-th motion set by: the one drawn (its take), but an
    /// online mod's gameplay clip (`frame_gameplay`).
    pub fn framed(&self, id: usize, sets: u32) -> Option<&Clip> {
        if self.frame_gameplay { self.motions.get(&id) } else { self.drawn_take(id, sets) }
    }
}

/// The match's head look this tick (`hst_sim::look`): a rotation (game rows) the head joint's clip pose is turned
/// by in its own frame, a stock or a mod rig alike.
#[derive(Component, Clone, Copy, PartialEq)]
pub struct HeadTurn(pub [[f32; 4]; 4]);

/// A spawned character: its data and the entity of every joint.
#[derive(Component)]
pub struct Rig {
    pub data: Arc<CharacterData>,
    pub joints: Vec<Entity>,
}

/// A voice line a mod character is speaking (looks only): per frame from `start` (seconds of virtual time), the
/// vowel target its mouth makes and how far open. While it speaks the mouth is the line's alone (the clip's own
/// mouth shapes would fight it), but for a take animated to its own line, which keeps its mouth; the eyes and, once
/// the line has no shapes left, the mouth are the clip's again. `id` is the line's play.
#[derive(Component, Clone)]
pub struct Talk {
    pub id: u64,
    pub start: f64,
    shapes: Arc<[(usize, f32)]>,
    mouths: Arc<[usize]>,
}

/// The mouth shapes a line moves through, by how high its pitch sits (zero crossings): rounded for low lines, open,
/// spread for bright ones; each the first of its row the face has (bare or after its object prefix). Faces name
/// them differently (vowels on some, only expressions on others), so the open row falls back to open expressions.
// ponytail: names from the mods' faces so far; a face with none of them keeps its clip's mouth
const SHAPES: [&[&str]; 3] = [
    &["u_mouth", "U_mouth", "o_mouth", "pucker_mouth"],
    &["a_mouth", "talk_mouth1", "talk_mouth", "openM_mouth", "openL_mouth", "shout_mouth", "surprise_mouth", "ayo_mouth", "amaze_mouth", "laugh_mouth", "joy_mouth"],
    &["i_mouth", "e_mouth"],
];

impl Talk {
    /// `data`'s mouth for mono `pcm` at `rate` Hz, or `None` without a shape to make (a face with no mouth to move).
    pub fn new(data: &CharacterData, id: u64, start: f64, pcm: &[i16], rate: u32) -> Option<Self> {
        let names = &data.morph_names;
        // a shape that barely parts the lips (a closed grin named `laugh`) talks with the mouth shut: only those
        // opening at least half the face's widest count, else the widest alone
        let open = |i: usize| data.mouth_open.get(i).copied().unwrap_or(1.0);
        let widest = (0..names.len()).filter(|&i| names[i].contains("mouth")).max_by(|&a, &b| open(a).total_cmp(&open(b)));
        let far = |i: &usize| open(*i) >= 0.5 * widest.map_or(0.0, open);
        let mut vowels: Vec<usize> = SHAPES
            .iter()
            .filter_map(|row| row.iter().find_map(|v| names.iter().position(|n| n.rsplit('\x01').next() == Some(*v))).filter(far))
            .collect();
        if vowels.is_empty() && !data.mouth_open.is_empty() {
            vowels.extend(widest.filter(|&i| open(i) > 0.0));
        }
        if vowels.is_empty() || rate == 0 {
            return None;
        }
        let mouths = names
            .iter()
            .enumerate()
            .filter(|(_, n)| n.contains("mouth"))
            .map(|(i, _)| i)
            .collect();
        Some(Self {
            id,
            start,
            shapes: mouth_track(&vowels, pcm, rate).into(),
            mouths,
        })
    }

    /// [`new`](Self::new) for the line `program`/`key` of `bank` (play `id`): a mod's own take, as `audio` plays it.
    pub fn of(data: &CharacterData, bank: &crate::audio::SoundBank, program: u8, key: u8, id: u64, start: f64) -> Option<Self> {
        let takes = bank.wav.get(&(program as usize))?;
        let (pcm, rate) = takes.get(key as usize % takes.len().max(1))?;
        Self::new(data, id, start, pcm, *rate)
    }

    /// The line a mod's take `id` drawn by the `sets`-th motion set says in place of `key` when `bank` holds its own
    /// takes of `program`: the take's own (`drawn_voice`), else `key` unless another take of `id` owns that line (a
    /// birdie cue over a plain celebration), then the next line no take owns, or none (silent).
    pub fn key(data: &CharacterData, bank: &crate::audio::SoundBank, program: u8, id: usize, sets: u32, key: u8) -> Option<u8> {
        let Some(n) = bank.wav.get(&(program as usize)).map(|t| t.len().max(1)) else { return Some(key) };
        if let Some(k) = data.drawn_voice(id, sets) {
            return Some(k);
        }
        let owned = |k: usize| data.visual.contains_key(&id) && data.take_voices.iter().any(|(&(m, _), &v)| m == id && v as usize % n == k);
        (key as usize % n..n).chain(0..n).find(|&k| !owned(k)).map(|k| k as u8)
    }

    /// The shape at `now` (seconds of virtual time), or `None` once the line is through.
    fn at(&self, now: f64) -> Option<(usize, f32)> {
        self.shapes
            .get(((now - self.start).max(0.0) * 60.0) as usize)
            .copied()
    }
}

/// One (vowel target, openness) per 1/60 s of mono `pcm` at `rate` Hz.
fn mouth_track(vowels: &[usize], pcm: &[i16], rate: u32) -> Vec<(usize, f32)> {
    let window = (rate / 60).max(1) as usize;
    let frames: Vec<(f32, f32)> = pcm
        .chunks(window)
        .map(|w| {
            let rms = (w.iter().map(|&s| (s as f32).powi(2)).sum::<f32>() / w.len() as f32).sqrt();
            let crossings =
                w.windows(2).filter(|p| (p[0] < 0) != (p[1] < 0)).count() as f32 / w.len() as f32;
            (rms, crossings)
        })
        .collect();
    let peak = frames.iter().map(|f| f.0).fold(1.0, f32::max);
    let mut sorted: Vec<f32> = frames.iter().map(|f| f.1).collect();
    sorted.sort_by(f32::total_cmp);
    // ponytail: loudness and zero crossings stand in for phonemes; a viseme track per line if mods ever ship one
    let mut open = 0.0f32;
    frames
        .iter()
        .map(|&(rms, zc)| {
            // quick to open, slower to close, as a jaw does; quiet under a tenth of the line's peak stays shut
            let target = ((rms / peak - 0.1) / 0.6).clamp(0.0, 1.0);
            open = if target > open {
                target
            } else {
                open * 0.75 + target * 0.25
            };
            let rank = sorted.partition_point(|&x| x < zc) as f32 / sorted.len() as f32;
            (
                vowels[((rank * vowels.len() as f32) as usize).min(vowels.len() - 1)],
                open,
            )
        })
        .collect()
}

#[cfg(test)]
#[test]
fn mouth_track_opens_on_sound_only() {
    let rate = 6000;
    let mut pcm = vec![0i16; 200];
    pcm.extend((0..400).map(|i| if i % 10 < 5 { 8000 } else { -8000 }));
    pcm.extend(vec![0i16; 600]);
    let track = mouth_track(&[3, 4], &pcm, rate);
    assert_eq!(track.len(), 12);
    assert_eq!(track[0].1, 0.0);
    assert_eq!(track[3].1, 1.0);
    assert!(track[11].1 < 0.2 && track[11].1 < track[7].1);
}


/// The motion a character plays: the game's motion number and its clock (`hst_sim::motion::Clock`), with the
/// sampled time one tick earlier (drawing blends the two).
#[derive(Component, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Motion {
    pub id: usize,
    pub clock: Clock,
    pub prev: f32,
    /// Bumped by whoever restarts the motion (lets a driver restart the same motion).
    pub serial: u32,
    /// The contact IK's turn of right hand, right forearm, right upper arm and left upper arm, and its weight.
    pub arm: Option<([[f32; 4]; 4], f32)>,
    /// A contact dive's turned `Racket` local (its rotation rows, the game's row matrix) this tick, if turned.
    pub racket: Option<[[f32; 4]; 4]>,
    /// The face playing (`CharacterData::faces`) and its clock.
    pub face: usize,
    pub face_clock: Clock,
    /// The face's `.UVA` clock: the game's motion start gives the UV player (anim slot 1) the face's index, loop,
    /// speed and time 0 as the morph player's, but it wraps by the `.UVA`'s own length.
    pub uv_clock: Clock,
    /// The crossfade from the outgoing motion, and this frame's mix weight (`true`: the held fade, the new motion's
    /// frame 0 over the frozen outgoing pose; else the outgoing pose over the new one).
    pub fade: Fade,
    pub mix: Option<(f32, bool)>,
    /// Bumped by every [`Motion::set`], a restart of the same motion included (the costume deformers restart).
    pub sets: u32,
    /// The clock of the clip drawn (`CharacterData::drawn`) and its sampled time one tick earlier: the gameplay
    /// clock's twin, wrapping by the drawn clip's length (a mod's own clip may outlast the donor's).
    pub drawn: Clock,
    pub drawn_prev: f32,
}

impl Default for Motion {
    fn default() -> Self {
        let clock = Clock::start(1.0, true, None);
        Motion { id: 0, clock, prev: 0.0, serial: 0, arm: None, racket: None, face: 0, face_clock: clock, uv_clock: clock, fade: Fade::default(), mix: None, sets: 0, drawn: clock, drawn_prev: 0.0 }
    }
}

impl Motion {
    /// The game's motion setter: restart motion `id` at its start.
    pub fn set(&mut self, id: usize, speed: f32, looping: bool, hold: Option<i32>, serial: u32) {
        // the soft follow-throughs 0x1c/0x1d keep the stroke's face; the face clock restarts with the motion
        // ponytail: the face clock ignores the crossfade hold; a team reaction (0x30..) starts on the winners' face (the
        // match moves the losers' to their `_2` take, `Motion::face` + 5)
        let face = if id == 0x1c || id == 0x1d { self.face } else { id };
        // crossfade length: the held count's frames, 8 for looping motions and whiffs, else a cut
        // ponytail: stand↔ready's track 6 (the game's longest-arc slerp) mixes like the others
        let frames = match hold {
            Some(n) => n + 1,
            None if looping || id == 0x27 || id == 0x28 => 8,
            None => 0,
        };
        let mut fade = self.fade;
        fade.start(frames, id as i32, hold.is_some(), self.id as i32, true, &self.clock);
        let face_clock = Clock::start(speed, looping, None);
        let clock = Clock::start(speed, looping, hold);
        *self = Motion { id, clock, prev: 0.0, serial, arm: self.arm, racket: self.racket, face, face_clock, uv_clock: face_clock, fade, mix: None, sets: self.sets.wrapping_add(1), drawn: clock, drawn_prev: 0.0 };
    }

    /// Switch to motion `id` from its start (keeps going if it already plays).
    pub fn play(&mut self, id: usize, speed: f32, looping: bool) {
        if self.id != id {
            self.set(id, speed, looping, None, self.serial);
        } else {
            self.clock.speed = speed;
            self.clock.looping = looping;
            self.face_clock.speed = speed;
            self.face_clock.looping = looping;
            self.uv_clock.speed = speed;
            self.uv_clock.looping = looping;
        }
    }
}

/// Row-vector game matrix → Bevy (column-vector) matrix: the rows become the columns.
fn mat(m: &[[f32; 4]; 4]) -> Mat4 {
    Mat4::from_cols_array_2d(m)
}

pub fn texture_image(t: &mtl::Texture) -> Image {
    use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let mut img = Image::new(
        Extent3d { width: t.width.max(1), height: t.height.max(1), depth_or_array_layers: 1 },
        TextureDimension::D2,
        if t.rgba.is_empty() { vec![255; 4 * (t.width.max(1) * t.height.max(1)) as usize] } else { t.rgba.clone() },
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    img
}

/// Materials of an MTL with their textures uploaded.
fn materials_of(mats: &mtl::Mtl, images: &mut impl Store<Image>, materials: &mut impl Store<StandardMaterial>) -> Vec<Handle<StandardMaterial>> {
    let tex: Vec<Handle<Image>> = mats.textures.iter().map(|t| crate::textures::add_mtl(images, texture_image(t), t)).collect();
    mats.materials
        .iter()
        .map(|m| {
            let [r, g, b, a] = m.color;
            materials.add(StandardMaterial {
                base_color: Color::linear_rgba(r, g, b, a),
                base_color_texture: m.texture.map(|t| tex[t].clone()),
                unlit: true,
                double_sided: true,
                cull_mode: None,
                // character texture alpha is not coverage (it holds shading masks): draw opaque
                alpha_mode: AlphaMode::Opaque,
                ..default()
            })
        })
        .collect()
}

/// The GS draws of `mats` for `model`'s batches (by its first packet's PRIM; raw texels), by the material's handle.
fn gs_of(model: &mdl::Model, mats: &mtl::Mtl, handles: &[Handle<StandardMaterial>], images: &mut impl Store<Image>) -> HashMap<AssetId<StandardMaterial>, Vec<crate::gs::GsMaterial>> {
    let tex: Vec<Handle<Image>> = mats
        .textures
        .iter()
        .map(|t| {
            let mut img = texture_image(t);
            img.texture_descriptor.format = bevy::render::render_resource::TextureFormat::Rgba8Unorm;
            crate::textures::add_mtl(images, img, t)
        })
        .collect();
    let mut out = HashMap::new();
    for (mi, (m, h)) in mats.materials.iter().zip(handles).enumerate() {
        let prim = model.materials.get(mi).and_then(|p| p.first()).map_or(0x10, |p| p.prim);
        let mut draws = crate::gs::GsMaterial::for_batch(m, prim, m.texture.map(|t| tex[t].clone()));
        draws.iter_mut().for_each(|g| g.uniform.lod_k = model.lod_k.get(mi).copied().unwrap_or(0.0));
        out.insert(h.id(), draws);
    }
    out
}

/// A skinned model's parts, one mesh per material (joints = the model's nodes), with its morph targets; `true`
/// where a part carries them. A character's or a court figure's: at Graphics → Mesh's share of triangles (B364).
pub fn skinned_parts<M: Asset>(model: &mdl::Model, handles: &[Handle<M>], meshes: &mut impl Store<Mesh>) -> Vec<(Handle<Mesh>, Handle<M>, bool)> {
    let parts = parts_at(model, handles, meshes, true);
    crate::occlusion::bake(meshes, parts.iter().map(|p| &p.0));
    parts
}

/// [`skinned_parts`] with every triangle whatever the Mesh setting (an effect's).
pub fn skinned_parts_whole<M: Asset>(model: &mdl::Model, handles: &[Handle<M>], meshes: &mut impl Store<Mesh>) -> Vec<(Handle<Mesh>, Handle<M>, bool)> {
    parts_at(model, handles, meshes, false)
}

fn parts_at<M: Asset>(model: &mdl::Model, handles: &[Handle<M>], meshes: &mut impl Store<Mesh>, detail: bool) -> Vec<(Handle<Mesh>, Handle<M>, bool)> {
    #[allow(clippy::type_complexity)]
    let mut by_material: HashMap<usize, (Vec<[f32; 3]>, Vec<[[f32; 3]; 2]>, Vec<[f32; 2]>, Vec<[f32; 4]>, Vec<[u16; 4]>, Vec<[f32; 4]>, Vec<u32>, Vec<Vec<[f32; 3]>>)> = HashMap::new();
    let targets = model.morph_names.len();
    for (material, verts, tris, morph) in model.skinned() {
        let e = by_material.entry(material).or_default();
        let base = e.0.len() as u32;
        // per target, every vertex of the material (0 where a packet has no morphs)
        e.7.resize(targets, Vec::new());
        for (t, offsets) in e.7.iter_mut().enumerate() {
            offsets.resize(base as usize, [0.0; 3]);
            offsets.extend(morph.get(t).cloned().unwrap_or_else(|| vec![[0.0; 3]; verts.len()]));
        }
        for v in &verts {
            e.0.push(v.pos);
            e.1.push(v.normals);
            e.2.push(v.uv);
            e.3.push(v.color.map(|c| c as f32 / 128.0));
            e.4.push(v.joints);
            e.5.push(v.weights);
        }
        e.6.extend(tris.iter().flatten().map(|i| i + base));
    }
    let mut parts = Vec::new();
    let mut keys: Vec<_> = by_material.keys().copied().collect();
    keys.sort();
    for m in keys {
        let (pos, nrm, uv, col, joint, weight, idx, morph) = by_material.remove(&m).unwrap();
        if idx.is_empty() {
            continue;
        }
        let n = pos.len();
        // B364: fewer triangles at Graphics → Mesh below 100 %, the faces' morphing vertices kept
        let moving: Vec<bool> = (0..n).map(|v| morph.iter().any(|t| t.get(v).is_some_and(|d| *d != [0.0; 3]))).collect();
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, crate::cull::usage(RenderAssetUsages::RENDER_WORLD))
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
            // VU1's per-bone normals (gs.wesl): the first joint's as the normal, the second's in the tangent slot
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm.iter().map(|n| n[0]).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, nrm.iter().map(|n| [n[1][0], n[1][1], n[1][2], 0.0]).collect::<Vec<_>>())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, bevy::mesh::VertexAttributeValues::Uint16x4(joint))
            .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weight)
            .with_inserted_indices(Indices::U32(idx));
        let kept = if detail { crate::lod::detail(&mut mesh, &moving) } else { None };
        let morphed = morph.iter().flatten().any(|d| *d != [0.0; 3]);
        if morphed {
            let attrs = morph.iter().flat_map(|t| (0..n).map(|v| bevy::mesh::morph::MorphAttributes::new(Vec3::from(t.get(v).copied().unwrap_or_default()), Vec3::ZERO, Vec3::ZERO)));
            mesh.set_morph_targets(attrs.collect());
        }
        crate::cull::bound(&mut mesh, morph.iter().map(|t| &t[..]));
        parts.push((crate::lod::keep(meshes, mesh, kept), handles.get(m).cloned().unwrap_or_default(), morphed));
    }
    parts

}

/// One skinned part's skin (P51): the rig joints its vertices use, in its mesh's joint-index order, and their inverse
/// binds. Bevy extracts and uploads one matrix per listed joint per part each frame, so a part lists only its own.
pub struct PartSkin {
    pub joints: Vec<usize>,
    pub binds: Handle<SkinnedMeshInverseBindposes>,
}

/// Each freshly built part's skin over `joints` (the rig's): its mesh's joint indices (and per-joint bounds) are
/// renumbered in place into its own list. Run once per mesh, right after it's built.
pub fn part_skins<M: Asset>(
    joints: &[Joint],
    parts: &[(Handle<Mesh>, Handle<M>, bool)],
    meshes: &mut impl Store<Mesh>,
    bindposes: &mut impl Store<SkinnedMeshInverseBindposes>,
) -> Vec<PartSkin> {
    parts
        .iter()
        .map(|(h, _, _)| {
            let list = meshes.get_mut(h).and_then(|m| compact(m, joints.len())).unwrap_or_else(|| (0..joints.len()).collect());
            let binds = bindposes.add(SkinnedMeshInverseBindposes::from(list.iter().map(|&j| joints[j].inverse_bind).collect::<Vec<_>>()));
            PartSkin { joints: list, binds }
        })
        .collect()
}

/// Renumber `mesh`'s joint indices to the joints it weights (non-zero, below `n`), in rig order; returns them. A
/// zero-weight slot points at the first (the shader still reads its matrix). None without a skin.
fn compact(mesh: &mut Mesh, n: usize) -> Option<Vec<usize>> {
    use bevy::mesh::VertexAttributeValues as V;
    let Some(V::Float32x4(ws)) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT) else { return None };
    let ws = ws.clone();
    let Some(V::Uint16x4(js)) = mesh.attribute_mut(Mesh::ATTRIBUTE_JOINT_INDEX) else { return None };
    let mut used = vec![false; n];
    for (j, w) in js.iter().zip(&ws) {
        (0..4).filter(|&k| w[k] != 0.0 && (j[k] as usize) < n).for_each(|k| used[j[k] as usize] = true);
    }
    let list: Vec<usize> = (0..n).filter(|&j| used[j]).collect();
    if list.is_empty() {
        return None;
    }
    let mut to = vec![0u16; n];
    list.iter().enumerate().for_each(|(i, &j)| to[j] = i as u16);
    for (j, w) in js.iter_mut().zip(&ws) {
        (0..4).for_each(|k| j[k] = if w[k] != 0.0 && (j[k] as usize) < n { to[j[k] as usize] } else { 0 });
    }
    if let Some(mut b) = mesh.skinned_mesh_bounds().cloned() {
        b.aabb_index_to_joint_index.iter_mut().for_each(|j| j.0 = to.get(j.0 as usize).copied().unwrap_or(0));
        mesh.set_skinned_mesh_bounds(Some(b));
    }
    Some(list)
}

/// Build a character from the disc: character `n` (0..9) in costume `costume`.
pub fn load_disc(
    iso: &mut Iso,
    n: usize,
    costume: usize,
    meshes: &mut impl Store<Mesh>,
    materials: &mut impl Store<StandardMaterial>,
    images: &mut impl Store<Image>,
    bindposes: &mut impl Store<SkinnedMeshInverseBindposes>,
) -> Result<CharacterData, String> {
    load_disc_with(iso, n, costume, meshes, materials, images, bindposes, None)
}

/// [`load_disc`] with only the motions `only` (B102: the select's previews play three; the rest are ~90 % of a load).
#[allow(clippy::too_many_arguments)]
pub fn load_disc_with(
    iso: &mut Iso,
    n: usize,
    costume: usize,
    meshes: &mut impl Store<Mesh>,
    materials: &mut impl Store<StandardMaterial>,
    images: &mut impl Store<Image>,
    bindposes: &mut impl Store<SkinnedMeshInverseBindposes>,
    only: Option<&[usize]>,
) -> Result<CharacterData, String> {
    let data = iso.read(&format!("PC/PC{n:02}C{costume:02}.XB")).map_err(|e| e.to_string())?;
    let arc = Archive::parse(&data).map_err(|e| e.0)?;
    let find = |suffix: &str| arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with(suffix)).and_then(|e| arc.read(e).ok());
    // pcNN_tTT_cCC: TT is the character's body type (standard, short, tall, …)
    let body = arc
        .entries
        .iter()
        .map(|e| e.name.to_ascii_lowercase())
        .filter_map(|name| name.rsplit(['\\', '/']).next().map(str::to_string))
        .find(|f| f.starts_with(&format!("pc{n:02}_t")) && f.ends_with(&format!("_c{costume:02}.mdl")))
        .map(|f| f.trim_end_matches(".mdl").to_string())
        .ok_or("no body model")?;
    let model = mdl::parse(&find(&format!("{body}.mdl")).ok_or("no body model")?).map_err(|e| e.0)?;
    let mats = mtl::parse(&find(&format!("{body}.mtl")).ok_or("no body MTL")?, find(&format!("{body}.mti")).as_deref()).map_err(|e| e.0)?;
    let _pre = crate::textures::prefetch(&mats);
    let handles = materials_of(&mats, images, materials);
    let mut gs = gs_of(&model, &mats, &handles, images);

    let joints: Vec<Joint> = (0..model.node_count)
        .map(|i| Joint {
            name: model.node_names[i].clone(),
            parent: model.node_parent[i],
            rest: Transform::from_matrix(mat(&model.node_local[i])),
            inverse_bind: mat(&model.node_bind[i]).inverse(),
        })
        .collect();

    let parts = skinned_parts(&model, &handles, meshes);
    let part_nodes = parts
        .iter()
        .map(|(_, h, _)| {
            let packets = handles.iter().position(|x| x == h).and_then(|m| model.materials.get(m)).map_or(&[][..], |p| &p[..]);
            let mut nodes: Vec<usize> = packets.iter().flat_map(|p| p.palette.iter().copied()).collect();
            nodes.sort();
            nodes.dedup();
            // ponytail: one swap flag per part (every bound disc part is one material, unswapped); per packet if a model mixes them
            (nodes, packets.first().is_some_and(|p| p.uv_swap))
        })
        .collect();
    let noise = find(&format!("{body}.noi")).and_then(|d| crate::noise::costume(&model, &d, &parts, meshes));

    let racket = disc_racket(&arc, n, meshes, materials, images, &mut gs)?;

    let skeleton = Skeleton { names: model.node_names.clone(), parent: model.node_parent.clone(), rest: model.node_local.clone() };
    // the game binds a face track to the target of the same name; others are dropped
    let Motions { motions, paths, pelvis, arm, faces, stance_ball } = disc_motions_with(iso, n, &skeleton, |name| model.morph_names.iter().position(|m| m == name), only)?;
    let binds = part_skins(&joints, &parts, meshes, bindposes);
    Ok(CharacterData { joints, parts, racket, motions, paths, binds, pelvis, arm, morph_names: model.morph_names.clone(), faces, part_nodes, stance_ball, skeleton, noise, gs, texture_face: None, visual: HashMap::new(), takes: HashMap::new(), own_faces: HashMap::new(), racketless: HashSet::new(), seats: HashMap::new(), take_voices: HashMap::new(), feet: None, grip: None, frame_gameplay: false, emote_ticks: HashMap::new(), voice_takes: HashMap::new(), size: 1.0, thigh_twist: hst_sim::pose::thigh_twist(n, costume), mouth_open: Vec::new() })
}

/// [`load_disc_with`] `scale` times the size (M11, a disc-body mod's §6 `scale`): every rest translation (so every
/// motion's reach, the arm table and the turn's pelvis table, rebound to the bigger skeleton) and the racket. The
/// mesh keeps its vertices: each joint's inverse bind scales what it carries into the joint's space, so skinning
/// (morphs included, and the per-joint cull boxes, which go through the same matrices) draws it `scale` times as big.
#[allow(clippy::too_many_arguments)]
pub fn load_disc_scaled(
    iso: &mut Iso,
    n: usize,
    costume: usize,
    scale: f32,
    meshes: &mut impl Store<Mesh>,
    materials: &mut impl Store<StandardMaterial>,
    images: &mut impl Store<Image>,
    bindposes: &mut impl Store<SkinnedMeshInverseBindposes>,
    only: Option<&[usize]>,
) -> Result<CharacterData, String> {
    let mut d = load_disc_with(iso, n, costume, meshes, materials, images, bindposes, only)?;
    if scale == 1.0 {
        return Ok(d);
    }
    d.size = scale;
    let grow = Mat4::from_scale(Vec3::splat(scale));
    for j in &mut d.joints {
        j.rest.translation *= scale;
        j.inverse_bind = grow * j.inverse_bind;
    }
    for r in &mut d.skeleton.rest {
        r[3][..3].iter_mut().for_each(|v| *v *= scale);
    }
    let names = d.morph_names.clone();
    let Motions { motions, paths, pelvis, arm, faces, stance_ball } = disc_motions_with(iso, n, &d.skeleton, |name| names.iter().position(|m| m == name), only)?;
    (d.motions, d.paths, d.pelvis, d.arm, d.faces, d.stance_ball) = (motions, paths, pelvis, arm, faces, stance_ball);
    // the pelvis keys are the body's own height, not scaled by a bone length: they grow with the body, and the arm
    // table is read again from the grown strokes
    let hip = d.skeleton.names.iter().position(|n| n == "Bip01Pelvis");
    for t in d.motions.values_mut().flat_map(|c| &mut c.tracks).filter(|t| Some(t.node) == hip) {
        t.scale *= scale;
    }
    let strokes: Option<Vec<Clip>> = (0x10..0x1c).map(|m| d.motions.get(&m).cloned()).collect();
    d.arm = strokes.map(|c| Arc::new(arm_table(&d.skeleton, &c, n as i32)));
    for b in &mut d.binds {
        b.binds = bindposes.add(SkinnedMeshInverseBindposes::from(b.joints.iter().map(|&j| d.joints[j].inverse_bind).collect::<Vec<_>>()));
    }
    for (h, _) in &d.racket {
        if let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = meshes.get_mut(h).and_then(|m| m.attribute_mut(Mesh::ATTRIBUTE_POSITION)) {
            pos.iter_mut().flatten().for_each(|v| *v *= scale);
        }
    }
    Ok(d)
}

/// The node names of disc character `n`'s body model (costume 0; every costume shares the skeleton).
pub fn disc_nodes(iso: &mut Iso, n: usize) -> Result<Vec<String>, String> {
    Ok(disc_body(iso, n)?.node_names)
}

/// The morph targets of disc character `n`'s body model (costume 0).
pub fn disc_morph_names(iso: &mut Iso, n: usize) -> Result<Vec<String>, String> {
    Ok(disc_body(iso, n)?.morph_names)
}

/// What a character takes from its disc motion set: the clips, root paths, pelvis rows, arm table, faces and the
/// serve stance's ball (see [`CharacterData`]).
pub struct Motions {
    pub motions: HashMap<usize, Clip>,
    pub paths: HashMap<usize, Path>,
    pub pelvis: Vec<[f32; 2]>,
    pub arm: Option<Arc<ArmTable>>,
    pub faces: HashMap<usize, Face>,
    pub stance_ball: Option<Path>,
}

/// The menu's inspect pose (`MENU/PC/PCnn.XB` `pcNN_pose.ANI`/`.MOR`), keyed past the game's motion numbers.
pub const POSE: usize = 0x40;

/// The characters whose inspect pose shows its end rather than frame 0.
const POSE_AT_END: [bool; 16] = [true, true, false, true, false, true, false, true, false, false, true, true, false, true, false, false];

/// The pose frame character `n`'s inspect screen holds (its motion never advances there): the clip's whole length −
/// 1 for the characters that show the end (Ashley a fixed 69), else 0.
pub fn pose_frame(n: usize, length: f32) -> f32 {
    match POSE_AT_END.get(n) {
        Some(true) if n == 0 => 69.0,
        Some(true) => (length as i32 - 1) as f32,
        _ => 0.0,
    }
}

/// Character `n`'s motions (`PCANI/PCnnANI.XB`), the shared team reactions (`PCDATA/PCCG0.XB`) and its inspect
/// pose ([`POSE`]), bound to `skeleton`; `target` binds a `.MOR` track name to a morph target.
pub fn disc_motions(iso: &mut Iso, n: usize, skeleton: &Skeleton, target: impl Fn(&str) -> Option<usize>) -> Result<Motions, String> {
    disc_motions_with(iso, n, skeleton, target, None)
}

/// [`disc_motions`], only the motions `only` (and their faces) if given.
pub fn disc_motions_with(iso: &mut Iso, n: usize, skeleton: &Skeleton, target: impl Fn(&str) -> Option<usize>, only: Option<&[usize]>) -> Result<Motions, String> {
    let counts = |t: &str| target(t).is_some();
    disc_motions_counted(iso, n, skeleton, &target, counts, only)
}

/// [`disc_motions_with`], each face's length over the tracks `counts` names ([`face_counted`]).
pub fn disc_motions_counted(iso: &mut Iso, n: usize, skeleton: &Skeleton, target: impl Fn(&str) -> Option<usize>, counts: impl Fn(&str) -> bool, only: Option<&[usize]>) -> Result<Motions, String> {
    let want = |id: usize| only.is_none_or(|o| o.contains(&id));
    // motions by the game's numbers
    let anims = iso.read(&format!("PCANI/PC{n:02}ANI.XB")).map_err(|e| e.to_string())?;
    let aarc = Archive::parse(&anims).map_err(|e| e.0)?;
    let mut motions = HashMap::new();
    let hip = skeleton.names.iter().position(|n| n == "Bip01Pelvis");
    let mut pelvis = vec![[0.0, 1.0]; 48];
    let mut paths = HashMap::new();
    let mut faces = HashMap::new();
    let mut stance_ball = None;
    for id in (0..ani::MOTIONS.len()).filter(|&id| want(id)) {
        let stem = ani::motion_name(id, n).unwrap().to_ascii_lowercase();
        let file = |ext: &str| aarc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with(&format!("{stem}.{ext}"))).and_then(|e| aarc.read(e).ok());
        // the game's face list takes the first 0x30 motions' faces; the team reactions' follow (below)
        if id < 0x30 {
            faces.extend(face_counted(file("mor"), file("uva"), skeleton, &target, &counts).map(|f| (id, f)));
        }
        let Some(e) = aarc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with(&format!("{stem}.ani2"))) else { continue };
        let Ok(a) = ani::parse(&aarc.read(e).map_err(|e| e.0)?) else { continue };
        // the motion numbers 0x30.. are the team reactions (below); the files of those names are ball paths
        if id < 0x30 {
            let clip = Clip::new(skeleton, &a);
            if let (Some(h), Some(row)) = (hip, pelvis.get_mut(id)) {
                *row = hst_sim::pose::pelvis_row(skeleton, &clip, h);
            }
            motions.insert(id, clip);
        }
        // the smash's and the serve's root paths (their contact IK scales the jump by its height at frame 8)
        if id == 0x30 || id == 0x31 {
            paths.extend(Path::new(&a).map(|p| (if id == 0x30 { 0x1f } else { 0x25 }, p)));
        }
        // gu_set's root path
        if id == 0x35 {
            paths.extend(Path::new(&a).map(|p| (0x2e, p)));
        }
        // the hit-by-the-ball motion's root path: the knock-back
        if id == 0x32 {
            paths.extend(Path::new(&a).map(|p| (hst_sim::motion::id::HIT_BY_BALL as usize, p)));
        }
        // the dive's (receive_f) root path
        if id == 51 {
            paths.extend(Path::new(&a).map(|p| (0x1e, p)));
        }
        if id == 52 {
            stance_ball = Path::new(&a);
        }
    }
    // doubles team reactions (motions 0x30..0x34): one skeletal clip each, shared by every character
    if (0x30..0x35).any(want)
        && let Ok(cg) = iso.read("PCDATA/PCCG0.XB")
    {
        let carc = Archive::parse(&cg).map_err(|e| e.0)?;
        for (k, stem) in ["co01_f", "co02_f", "co03", "co04", "co05"].iter().enumerate() {
            // the character's own faces for them: the point's winners' (`TEAM` + k) and the losers' `_2` take (5 on)
            for (face, take) in [(0x30 + k, ""), (0x35 + k, "_2")] {
                let file = |ext: &str| {
                    let name = format!("mtgrl/pc{n:02}/re_pc{n:02}_{stem}{take}.{ext}");
                    carc.entries.iter().find(|e| e.name.to_ascii_lowercase().replace('\\', "/").ends_with(&name)).and_then(|e| carc.read(e).ok())
                };
                faces.extend(face_counted(file("mor"), file("uva"), skeleton, &target, &counts).map(|f| (face, f)));
            }
            let name = format!("mtgrl/re_pc00_{stem}.ani2");
            let Some(e) = carc.entries.iter().find(|e| e.name.to_ascii_lowercase().replace('\\', "/").ends_with(&name)) else { continue };
            let Ok(a) = ani::parse(&carc.read(e).map_err(|e| e.0)?) else { continue };
            motions.insert(0x30 + k, Clip::new(skeleton, &a));
            let name = format!("mtgrl/re_pc00_{stem}_dummy.ani2");
            let Some(e) = carc.entries.iter().find(|e| e.name.to_ascii_lowercase().replace('\\', "/").ends_with(&name)) else { continue };
            let Ok(a) = ani::parse(&carc.read(e).map_err(|e| e.0)?) else { continue };
            paths.extend(Path::new(&a).map(|p| (0x30 + k, p)));
        }
    }
    // the menu's inspect pose (hierarchical: the scene's own nodes bind to nothing and drop out)
    if want(POSE)
        && let Ok(d) = iso.read(&format!("MENU/PC/PC{n:02}.XB"))
    {
        let marc = Archive::parse(&d).map_err(|e| e.0)?;
        let file = |ext: &str| marc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with(&format!("pc{n:02}_pose.{ext}"))).and_then(|e| marc.read(e).ok());
        if let Some(a) = file("ani").and_then(|d| ani::parse(&d).ok()) {
            motions.insert(POSE, Clip::new(skeleton, &a));
        }
        faces.extend(face_counted(file("mor"), file("uva"), skeleton, &target, &counts).map(|f| (POSE, f)));
    }
    let strokes: Option<Vec<Clip>> = (0x10..0x1c).map(|m| motions.get(&m).cloned()).collect();
    let arm = strokes.map(|c| Arc::new(arm_table(skeleton, &c, n as i32)));
    Ok(Motions { motions, paths, pelvis, arm, faces, stance_ball })
}

/// Character `n`'s racket from its costume archive `arc`: a rigid model in its own space, carried by the `Racket`
/// joint; its GS draws go into `gs`.
pub fn disc_racket(
    arc: &Archive,
    n: usize,
    meshes: &mut impl Store<Mesh>,
    materials: &mut impl Store<StandardMaterial>,
    images: &mut impl Store<Image>,
    gs: &mut HashMap<AssetId<StandardMaterial>, Vec<crate::gs::GsMaterial>>,
) -> Result<Vec<(Handle<Mesh>, Handle<StandardMaterial>)>, String> {
    let find = |suffix: &str| arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with(suffix)).and_then(|e| arc.read(e).ok());
    let mut racket = Vec::new();
    let rk = format!("racket_{n:02}");
    if let (Some(rm), Some(rt)) = (find(&format!("{rk}.mdl")), find(&format!("{rk}.mtl"))) {
        let rmodel = mdl::parse(&rm).map_err(|e| e.0)?;
        let rmats = mtl::parse(&rt, find(&format!("{rk}.mti")).as_deref()).map_err(|e| e.0)?;
        let _pre = crate::textures::prefetch(&rmats);
        let rh = materials_of(&rmats, images, materials);
        gs.extend(gs_of(&rmodel, &rmats, &rh, images));
        // the gut (TEST mode 25 in an ABE batch): A ≥ 0x70 writes colour and Z, the rest colour only, both blended
        // (Cs − Cd)·As + Cd; its texels are 0 or 0x80, so the holes between the strings show what is behind
        // ponytail: drawn without Z for the A ≥ 0x70 half too; nothing in the racket sits behind the strings but the frame
        for ((m, h), packets) in rmats.materials.iter().zip(&rh).zip(&rmodel.materials) {
            let mode = i16::from_le_bytes([m.header[0x1e], m.header[0x1f]]);
            if (20..30).contains(&mode) && packets.iter().any(|p| p.prim & 0x40 != 0)
                && let Some(mat) = materials.get_mut(h)
            {
                mat.alpha_mode = AlphaMode::Blend;
            }
        }
        for (mi, packets) in rmodel.materials.iter().enumerate() {
            let (mut pos, mut nrm, mut uv, mut col, mut idx) = (vec![], vec![], vec![], vec![], vec![]);
            for pk in packets {
                let base = pos.len() as u32;
                for v in &pk.vertices {
                    pos.push(v.pos);
                    nrm.push(v.normal);
                    uv.push(v.uv);
                    col.push(v.color.map(|c| c as f32 / 128.0));
                }
                idx.extend(pk.triangles.iter().flatten().map(|i| i + base));
            }
            if idx.is_empty() {
                continue;
            }
            let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
                .with_inserted_indices(Indices::U32(idx));
            let kept = crate::lod::detail(&mut mesh, &[]);
            racket.push((crate::lod::keep(meshes, mesh, kept), rh.get(mi).cloned().unwrap_or_default()));
        }
    }

    Ok(racket)
}

/// A rigid model's GS draws, on a part worn on a rig's joint (the handicap weights): lit with the rig as its body is
/// (`shade`), though they aren't in the rig's own `CharacterData::gs`.
#[derive(Component, Clone)]
pub struct WornGs(pub Vec<crate::gs::GsMaterial>);

/// A rigid model `{stem}.mdl` (with its `.mtl`/`.mti`) from `arc`, to wear on a joint: one mesh per material, in the
/// model's own space, with its material and GS draws. Drawn two-sided: a left-hander's weight hangs unmirrored off
/// the mirrored rig.
pub fn worn(
    arc: &Archive,
    stem: &str,
    meshes: &mut impl Store<Mesh>,
    materials: &mut impl Store<StandardMaterial>,
    images: &mut impl Store<Image>,
) -> Result<Vec<(Handle<Mesh>, Handle<StandardMaterial>, WornGs)>, String> {
    let get = |name: &str| arc.entries.iter().find(|e| e.name.replace('\\', "/").to_ascii_lowercase().ends_with(name)).and_then(|e| arc.read(e).ok());
    let model = mdl::parse(&get(&format!("/{stem}.mdl")).ok_or(format!("{stem}.mdl missing"))?).map_err(|e| e.0)?;
    let mats = mtl::parse(&get(&format!("/{stem}.mtl")).ok_or(format!("{stem}.mtl missing"))?, get(&format!("/{stem}.mti")).as_deref()).map_err(|e| e.0)?;
    let _pre = crate::textures::prefetch(&mats);
    let handles = materials_of(&mats, images, materials);
    let mut gs = gs_of(&model, &mats, &handles, images);
    let mut out = Vec::new();
    for (mi, packets) in model.materials.iter().enumerate() {
        let (mut pos, mut nrm, mut uv, mut col, mut idx) = (vec![], vec![], vec![], vec![], vec![]);
        for pk in packets {
            let base = pos.len() as u32;
            for v in &pk.vertices {
                pos.push(v.pos);
                nrm.push(v.normal);
                uv.push(v.uv);
                col.push(v.color.map(|c| c as f32 / 128.0));
            }
            idx.extend(pk.triangles.iter().flatten().map(|i| i + base));
        }
        let Some(h) = handles.get(mi).filter(|_| !idx.is_empty()) else { continue };
        let mut draws = gs.remove(&h.id()).unwrap_or_default();
        draws.iter_mut().for_each(|d| d.key.cull = false);
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nrm)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
            .with_inserted_indices(Indices::U32(idx));
        let kept = crate::lod::detail(&mut mesh, &[]);
        out.push((crate::lod::keep(meshes, mesh, kept), h.clone(), WornGs(draws)));
    }
    Ok(out)
}

/// Build a background figure (umpire, spectator, creature) from a court archive: the model `{stem}.MDL` with its
/// MTL/MTI and the clips `anims` (motion k = the kth file; a missing file leaves k unset). Paths are matched
/// case-blind against the archive's names, ending in `stem`.
pub fn load_npc(
    arc: &Archive,
    stem: &str,
    anims: &[String],
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    bindposes: &mut Assets<SkinnedMeshInverseBindposes>,
) -> Option<CharacterData> {
    let find = |name: &str| {
        let name = name.to_ascii_lowercase();
        arc.entries.iter().find(|e| e.name.to_ascii_lowercase().replace('\\', "/").ends_with(&name)).and_then(|e| arc.read(e).ok())
    };
    let model = mdl::parse(&find(&format!("{stem}.mdl"))?).ok()?;
    let mats = mtl::parse(&find(&format!("{stem}.mtl"))?, find(&format!("{stem}.mti")).as_deref()).ok()?;
    let _pre = crate::textures::prefetch(&mats);
    let handles = materials_of(&mats, images, materials);
    let gs = gs_of(&model, &mats, &handles, images);
    // their texture alpha is coverage: TEST mode 10..19 keeps A ≥ 0x40, 20..29 blends (the ground shadow quad)
    // ponytail: mode 20..29's A ≥ 0x70 half writes Z on the PS2; drawn blended without it
    for (m, h) in mats.materials.iter().zip(&handles) {
        let mode = i16::from_le_bytes([m.header[0x1e], m.header[0x1f]]);
        if let (10..=29, Some(mut mat)) = (mode, materials.get_mut(h)) {
            mat.alpha_mode = if mode < 20 { AlphaMode::Mask(0.5) } else { AlphaMode::Blend };
        }
    }
    let joints: Vec<Joint> = (0..model.node_count)
        .map(|i| Joint {
            name: model.node_names[i].clone(),
            parent: model.node_parent[i],
            rest: Transform::from_matrix(mat(&model.node_local[i])),
            inverse_bind: mat(&model.node_bind[i]).inverse(),
        })
        .collect();
    let skeleton = Skeleton { names: model.node_names.clone(), parent: model.node_parent.clone(), rest: model.node_local.clone() };
    let motions = anims
        .iter()
        .enumerate()
        .filter_map(|(k, a)| Some((k, Clip::new(&skeleton, &ani::parse(&find(a)?).ok()?))))
        .collect();
    let parts = skinned_parts(&model, &handles, meshes);
    let binds = part_skins(&joints, &parts, meshes, bindposes);
    Some(CharacterData {
        parts,
        joints,
        racket: Vec::new(),
        motions,
        paths: HashMap::new(),
        binds,
        pelvis: Vec::new(),
        arm: None,
        morph_names: model.morph_names.clone(),
        mouth_open: Vec::new(),
        faces: HashMap::new(),
        part_nodes: Vec::new(),
        stance_ball: None,
        skeleton,
        noise: None,
        gs,
        texture_face: None,
        visual: HashMap::new(),
        takes: HashMap::new(),
        own_faces: HashMap::new(),
        racketless: Default::default(),
        seats: HashMap::new(),
        take_voices: HashMap::new(),
        feet: None,
        grip: None,
        frame_gameplay: false,
        emote_ticks: HashMap::new(),
        voice_takes: HashMap::new(),
        size: 1.0,
        thigh_twist: 1.0,
    })
}

/// Spawn a character under `parent` (game space); returns its root (carry `Transform` and `Motion` on it).
pub fn spawn(commands: &mut Commands, data: &Arc<CharacterData>, parent: Entity) -> Entity {
    let weights = bevy::mesh::morph::MorphWeights::new(vec![0.0; data.morph_names.len()], None).unwrap_or_default();
    let root = commands.spawn((Transform::default(), Visibility::default(), Motion::default(), weights)).id();
    commands.entity(parent).add_child(root);
    // P41: only the joints over the racket carry a visibility (it inherits the rig's through them); the rest are
    // transforms alone, so the per-view visibility checks don't walk them
    let racket = data.joint("Racket").filter(|_| !data.racket.is_empty());
    let mut shown = vec![false; data.joints.len()];
    let mut up = racket;
    while let Some(j) = up {
        shown[j] = true;
        up = data.joints[j].parent;
    }
    let joints: Vec<Entity> = data.joints.iter().zip(&shown).map(|(j, &v)| if v { commands.spawn((j.rest, Visibility::default())).id() } else { commands.spawn(j.rest).id() }).collect();
    for (i, j) in data.joints.iter().enumerate() {
        let up = j.parent.map_or(root, |p| joints[p]);
        commands.entity(up).add_child(joints[i]);
    }
    // a skinned part's bind-pose bounds don't follow it posed (the eyes, on the `eye` joint alone, were culled in
    // close-ups): culled by bounds that follow its joints (B345, `cull.rs`), or not at all with the setting off
    for ((mesh, material, morphed), b) in data.parts.iter().zip(&data.binds) {
        let skin = SkinnedMesh { inverse_bindposes: b.binds.clone(), joints: b.joints.iter().map(|&j| joints[j]).collect() };
        let part = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), skin, Transform::default(), crate::cull::Cullable)).id();
        if let Some(t) = morphed.then(|| crate::cpu_morph::targets(mesh.id())).flatten() {
            commands.entity(part).insert(crate::cpu_morph::Face::new(root, mesh.id(), t));
        } else if *morphed {
            commands.entity(part).insert(bevy::mesh::morph::MeshMorphWeights::Reference(root));
        }
        commands.entity(root).add_child(part);
    }
    if let Some(r) = data.joint("Racket") {
        for (mesh, material) in &data.racket {
            let part = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), Transform::default(), crate::cull::Cullable)).id();
            // a disc character's racket is drawn unmirrored, as the original; a mod's (only mods have a grip) as
            // made: its racket may sit off the joint's axis, in its own palm, and a flip would take it out of the hand
            if data.grip.is_none() {
                commands.entity(part).insert(RacketPart);
            }
            commands.entity(joints[r]).add_child(part);
        }
    }
    commands.entity(root).insert(Rig { data: data.clone(), joints });
    root
}

/// A racket mesh (a first GS draw or a second one beside it), kept unmirrored by `unmirror_rackets`.
#[derive(Component)]
pub struct RacketPart;

/// Draw every racket unmirrored: the original places the racket model at its joint with the matrix's x row times the
/// player's hand, so on a left-hander's mirrored body it is a right-hander's racket again (the frame's dark edge at
/// the bottom of the head, the off hand's fingers over the bottom rim, not through the strings). After propagation,
/// so the frame drawn has it.
pub fn unmirror_rackets(mut parts: Query<(&ChildOf, &mut Transform, &mut GlobalTransform), With<RacketPart>>, joints: Query<&GlobalTransform, Without<RacketPart>>) {
    for (up, mut t, mut g) in &mut parts {
        let Ok(joint) = joints.get(up.parent()) else { continue };
        let x = if joint.affine().matrix3.determinant() < 0.0 { -1.0 } else { 1.0 };
        if t.scale.x != x {
            t.scale.x = x;
            *g = joint.mul_transform(*t);
        }
    }
}

/// A background figure (`shadow::Minor`) hidden itself: not posed while it stays so (P41). Its own `Visibility` is set
/// in the tick (`npcs::step`), ahead of `animate`, so the frame it shows again is posed.
pub fn put_away(minor: bool, shown: Option<&Visibility>) -> bool {
    minor && shown == Some(&Visibility::Hidden)
}

/// Hide a character's racket while it plays a clip of its own drawn without one (`CharacterData::racketless`).
pub fn racket_shown(rigs: Query<(&Rig, &Motion)>, mut shown: Query<&mut Visibility>) {
    for (rig, motion) in &rigs {
        let Some(mut v) = rig.data.joint("Racket").and_then(|r| shown.get_mut(rig.joints[r]).ok()) else { continue };
        v.set_if_neq(if rig.data.drawn_racketless(motion.id, motion.sets) { Visibility::Hidden } else { Visibility::Inherited });
    }
}

/// Frames a seat takes to pop in or out.
const SEAT_POP: f32 = 6.0;

/// Draw a mod character's seat while it plays a clip of its own that sits on one (`CharacterData::seats`): it pops
/// up from the floor as the clip starts and back down once the motion moves on (a clip ending seated holds its last
/// frame on it). Looks only. A post-point reaction's turn (`CharacterData::reaction_turn`) turns the seat with the
/// body, so it stays under it; it keeps that turn while it pops out.
pub fn seats(mut commands: Commands, rigs: Query<(Entity, &Rig, &Motion, Has<OwnFacing>)>, mut shown: Local<HashMap<Entity, (Entity, (usize, u32), f32, Quat)>>) {
    // ease-out-back: a quick overshoot reads as a pop
    let pop = |x: f32| {
        let x = x.clamp(0.0, 1.0) - 1.0;
        1.0 + 2.7 * x * x * x + 1.7 * x * x
    };
    for (root, rig, motion, own_facing) in &rigs {
        let key = (motion.id, motion.sets);
        let seat = rig.data.drawn_seat(motion.id, motion.sets);
        let s = match shown.get_mut(&root) {
            Some((_, k, s, turn)) if *k == key => {
                *s = pop(motion.drawn.time / SEAT_POP);
                *turn = seat_turn(rig, motion, own_facing);
                *s
            }
            // the motion moved on: shrink what's left, then go
            Some((e, _, s, _)) => {
                *s -= 1.0 / SEAT_POP;
                if *s > 0.0 {
                    *s
                } else {
                    commands.entity(*e).despawn();
                    shown.remove(&root);
                    continue;
                }
            }
            None => {
                let Some(parts) = seat else { continue };
                let e = commands.spawn((Transform::from_scale(Vec3::ZERO), Visibility::default(), ChildOf(root))).id();
                for (mesh, material) in parts {
                    commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), Transform::default(), ChildOf(e)));
                }
                shown.insert(root, (e, key, 0.0, seat_turn(rig, motion, own_facing)));
                continue;
            }
        };
        if let Some((e, _, _, turn)) = shown.get(&root) {
            commands.entity(*e).insert(Transform::from_scale(Vec3::splat(s.max(0.0))).with_rotation(*turn));
        }
    }
    // a rig gone (the match or the card torn down) takes its seat with it as its child
    shown.retain(|r, _| rigs.contains(*r));
}

/// The turn `animate` draws the root of `motion`'s clip with (a mod's own post-point reaction outside its own
/// facing), none for every other clip.
fn seat_turn(rig: &Rig, motion: &Motion, own_facing: bool) -> Quat {
    (!own_facing)
        .then(|| rig.data.drawn_take(motion.id, motion.sets).and_then(|c| rig.data.reaction_turn(motion.id, c)))
        .flatten()
        .unwrap_or(Quat::IDENTITY)
}

/// Sample every character's motion into its joints (unkeyed joints at rest, as the game binds a motion).
///
/// P43: the pose at each end of the tick (the last two ticks' sampled times) is sampled once (in host arithmetic,
/// `Clip::sample_drawn`) and kept, and a frame between ticks blends the two poses (slerp, lerp) instead of sampling
/// the clip at the blended time; joints and face weights are written only when they change.
/// A rig drawn off court (a menu preview) or emoting in the match: a mod's own post-point reaction clip keeps its
/// root there, as made, instead of turning where the donor's does for the match's post-point shots
/// (`CharacterData::reaction_turn`).
#[derive(Component)]
pub struct OwnFacing;

pub fn animate(
    time: Res<Time<Fixed>>,
    now: Res<Time>,
    mut rigs: Query<(Entity, &Rig, &Motion, &mut bevy::mesh::morph::MorphWeights, Has<crate::shadow::Minor>, Option<&Visibility>, Option<&Talk>, Has<OwnFacing>, Option<&HeadTurn>)>,
    mut joints: Query<&mut Transform>,
    mut cache: Local<bevy::platform::collections::HashMap<Entity, Posing>>,
    mut frame: Local<u32>,
    hz: Option<Res<crate::match_speed::MatchHz>>,
) {
    *frame = frame.wrapping_add(1);
    // M176: fixed-clock seconds to ticks at the match's rate (60 in the menus)
    let tps = hz.map_or(60.0, |h| h.hz());
    for (root, rig, motion, mut weights, minor, shown, talk, own_facing, head) in &mut rigs {
        if put_away(minor, shown) {
            continue;
        }
        let c = cache.entry(root).or_default();
        c.frame = *frame;
        c.face(rig, motion, talk, now.elapsed_secs_f64(), &mut weights);
        let Some(new) = rig.data.drawn_take(motion.id, motion.sets) else { continue };
        // a mod's own clip that the game starts or ends with a cut (an emote, a reaction) eases in from the pose last
        // drawn, and the clip after it eases out of it alike (an emote cut where its clip stops moving)
        // the motion after a serve eases in over SERVE_EASE from the pose drawn (the serve's tail already turned to
        // ready, below) instead of the game's crossfade from the serve's end pose. A set while easing eases on from the
        // pose drawn, so the next motion doesn't jump.
        let serve = |id: i32| [hst_sim::motion::id::SERVE, hst_sim::motion::id::SERVE_UNDER].contains(&id);
        let after_serve = motion.fade.clip && serve(motion.fade.id);
        if c.sets != motion.sets {
            let swung_at = c.set_at;
            (c.sets, c.set_at) = (motion.sets, time.elapsed_secs_f64());
            // B701: standing after a serve carries on the ready stance its tail bobbed in (on its own clock, below)
            // instead of starting the stance over: the tail's clock is frames since the swing's set less
            // SERVE_READY.0, the motion's drawn time lags its set by a tick
            c.stand_on = (after_serve && motion.id == hst_sim::motion::id::STAND as usize)
                .then(|| (motion.sets, ((c.set_at - swung_at) * tps).round() as f32 - SERVE_READY.0 + 1.0));
            let carried = c.stand_on.is_some() && c.ready_w >= 1.0;
            let own = rig.data.own(new);
            let ease = if motion.mix.is_none() && (own || c.own) {
                Some(EASE_IN)
            } else if after_serve {
                // the stance already drawn whole carries straight on (an ease from it stalled the body a tick)
                (!carried).then_some(SERVE_EASE)
            } else if c.last >= hst_sim::motion::id::HIT_BY_BALL as usize && motion.clock.looping && rig.data.noise.as_ref().is_some_and(|n| !n.springs.is_empty()) {
                // from a reaction or an emote back to standing or running: the game's 8-frame crossfade jerked the head,
                // and spring hair flew up (only there: eased, strokes and runs looked slow)
                Some(SETTLE_EASE)
            } else {
                (!c.from.is_empty()).then_some(c.ease)
            };
            c.from.clear();
            if let Some(n) = ease {
                c.from.extend_from_slice(&c.drawn);
                c.from_offset = false;
                (c.eased, c.ease) = (time.elapsed_secs_f64(), n);
            }
            c.own = own;
            c.last = motion.id;
        }
        // placed somewhere new (a point's set-up) the pose cuts, as the game's does: no ease from where it was
        let at = joints.get(root).map(|t| t.translation).ok();
        if let (Some(a), Some(b)) = (c.at, at)
            && a.distance(b) > 0.5
        {
            c.from.clear();
        }
        c.at = at;
        // the outgoing motion was the set before this one
        let fading = rig.data.drawn_take(motion.fade.id as usize, motion.sets.wrapping_sub(1)).filter(|_| motion.fade.clip && !after_serve);
        // between the last two ticks' sampled times (across a loop's wrap); a mod's own clip on its own clock
        let (a, b) = if rig.data.visual.contains_key(&motion.id) { (motion.drawn_prev, motion.drawn.sampled) } else { (motion.prev, motion.clock.sampled) };
        let b = if b < a && motion.clock.looping { b + new.length } else { b };
        // B701: the stand after a serve on the tail's clock; its first tick (the set's frame 0 sampled twice) moves
        // on from the frame before it as the tail did
        let (a, b) = match c.stand_on.filter(|s| s.0 == motion.sets) {
            Some((_, on)) => (if a == 0.0 && b == 0.0 { -1.0 } else { a } + on, b + on),
            None => (a, b),
        };
        // and that stand fading out into the next motion: its outgoing pose on the same clock
        let fade_on = c
            .stand_on
            .filter(|s| s.0 == motion.sets.wrapping_sub(1) && motion.fade.id == hst_sim::motion::id::STAND)
            .map_or(0.0, |s| s.1);
        // the base pose, and the pose mixed over its first 23 tracks (the player's blend count) by the fade; a held
        // fade's pose doesn't move within the tick
        // the fade's weight and outgoing time as the tick before this one left them, so the mix moves between ticks
        // too (drawn at both ends' alike, it stepped at 60 Hz and stood still between on a faster screen); a new fade
        // starts from the outgoing pose all in (the held fade's new pose not at all)
        let mix = motion.mix.map(|(w, held)| (w, motion.fade.sampled, held));
        if c.mix_at != time.elapsed_secs_f64() || c.mix_sets != motion.sets {
            c.mix_then = match (c.mix_now, mix) {
                (_, None) => None,
                (Some(now), Some(m)) if c.mix_sets == motion.sets && now.2 == m.2 => Some(now),
                (_, Some((_, t, held))) => Some((if held { 0.0 } else { 1.0 }, t, held)),
            };
            (c.mix_now, c.mix_at, c.mix_sets) = (mix, time.elapsed_secs_f64(), motion.sets);
        }
        let then = c.mix_then.map_or((0.0, 0.0), |m| (m.0, m.1));
        let (clip, ends, overs) = match (motion.mix, fading) {
            (Some((w, true)), Some(old)) => (old, [motion.fade.sampled; 2], [Some((new, 0.0, then.0)), Some((new, 0.0, w))]),
            (Some((w, false)), Some(old)) => {
                let o = |t: f32| if fade_on == 0.0 { t } else { old.wrap(t + fade_on, motion.fade.looping) };
                (new, [new.wrap(a, motion.clock.looping), new.wrap(b, motion.clock.looping)], [Some((old, o(then.1), then.0)), Some((old, o(motion.fade.sampled), w))])
            }
            _ => (new, [new.wrap(a, motion.clock.looping), new.wrap(b, motion.clock.looping)], [None; 2]),
        };
        let keys = [0, 1].map(|e| PoseKey::new(&rig.data, clip, ends[e], overs[e]));
        let k = c.ends(&rig.data, keys, clip, overs);
        let f = if keys[0] == keys[1] { 0.0 } else { time.overstep_fraction() };
        let over = overs[1].map(|(o, t, w)| (o, t, overs[0].map_or(w, |p| p.2 + (w - p.2) * f)));
        // the arm IK's turns drawn between the last tick's and this one's, as the pose is (at this tick's alone, the
        // racket arm stepped at 60 Hz as the serve's IK let go)
        if c.arm_at != time.elapsed_secs_f64() {
            c.arm(rig, motion.arm);
            let now = c.arm.as_ref().filter(|_| motion.arm.is_some()).map_or(Vec::new(), |a| a.1.clone());
            c.arm_then = std::mem::replace(&mut c.arm_now, now);
            c.arm_at = time.elapsed_secs_f64();
            c.racket_then = std::mem::replace(&mut c.racket_now, motion.racket.map(drawn_turn));
        }
        let g = time.overstep_fraction();
        // B701: the serve's contact IK, held through its follow-through (which the ready stance covers) and let go
        // over a few ticks once the server stands, isn't drawn on the stance carried on from it: it threw the racket
        // arm back in a frame
        let serve_arm = c.stand_on.is_some_and(|s| s.0 == motion.sets);
        let turn = |j: usize| {
            if serve_arm {
                return None;
            }
            let at = |v: &[(usize, Quat)]| v.iter().find(|a| a.0 == j).map(|a| a.1);
            match (at(&c.arm_then), at(&c.arm_now)) {
                (None, None) => None,
                (a, b) => Some(a.unwrap_or(Quat::IDENTITY).slerp(b.unwrap_or(Quat::IDENTITY), g)),
            }
        };
        let (pa, pb) = (&c.poses[k[0]].1, &c.poses[k[1]].1);
        let racket_joint = rig.data.joint("Racket");
        let mut drawn = std::mem::take(&mut c.drawn);
        drawn.clear();
        for (j, (&(qa, va), &(qb, vb))) in pa.iter().zip(pb).enumerate().take(rig.data.joints.len()) {
            let mut rotation = if f == 0.0 { qa } else { qa.slerp(qb, f) };
            // the contact IK turns the arm joints in their parents' frames (the game's local·Q, rows; translation kept)
            if let Some(q) = turn(j) {
                rotation = (q * rotation).normalize();
            }
            // a contact dive's racket turn replaces the racket's rotation (drawn between the two ticks')
            if Some(j) == racket_joint && !serve_arm {
                match (c.racket_then, c.racket_now) {
                    (None, None) => {}
                    (a, b) => rotation = a.unwrap_or(rotation).slerp(b.unwrap_or(rotation), g).normalize(),
                }
            }
            drawn.push((rotation, if f == 0.0 { va } else { va.lerp(vb, f) }));
        }
        // the head look turns the head in its own frame (the game's R·local, rows)
        // eased by frame, so its steps and snaps (tracking on/off, a new motion) don't show
        let want = head.map_or(Quat::IDENTITY, |HeadTurn(r)| Quat::from_mat4(&mat(r)));
        c.head = c.head.slerp(want, 1.0 - (-now.delta_secs() / HEAD_EASE).exp()).normalize();
        if let Some(d) = rig.data.joint("Bip01Head").and_then(|j| drawn.get_mut(j)) {
            d.0 = (d.0 * c.head).normalize();
        }
        // the serve's follow-through turns into the ready stance (standing, bobbing from its start) as the racket comes
        // round, instead of holding it behind the back until the next motion flips it to the front (looks only); before
        // the feet, so the stance is planted as its own clip will be when it takes over (after them, the hips dipped and
        // came back up at the hand-off)
        let stand = rig.data.drawn(hst_sim::motion::id::STAND as usize).filter(|_| over.is_none() && serve(motion.id as i32));
        let mut ready = 0.0;
        if let Some(stand) = stand {
            let t = ends[0] + (ends[1] - ends[0]) * f;
            let w = ((t - SERVE_READY.0) / (SERVE_READY.1 - SERVE_READY.0)).clamp(0.0, 1.0);
            if w > 0.0 {
                ready = w * w * (3.0 - 2.0 * w);
                // on its own clock: the serve's holds its end
                let since = ((time.elapsed_secs_f64() - c.set_at) * tps) as f32 + time.overstep_fraction();
                pose_at(&rig.data.joints, stand, stand.wrap((since - SERVE_READY.0).max(0.0), true), &mut c.ready);
                for (d, &(q, v)) in drawn.iter_mut().zip(&c.ready) {
                    *d = (d.0.slerp(q, ready), d.1.lerp(v, ready));
                }
            }
        }
        c.ready_w = ready;
        // a mod's feet on the ground where the donor's are (B543)
        if let Some(feet) = &rig.data.feet
            && drawn.len() == rig.data.joints.len()
        {
            // one lift per clip, not per frame: re-pinning the lower foot each frame bobbed a walk up and down
            let mut lift = c.lift(&rig.data, feet, clip);
            if let Some((other, _, w)) = over {
                lift += (c.lift(&rig.data, feet, other) - lift) * w;
            }
            if let Some(stand) = stand.filter(|_| ready > 0.0) {
                lift += (c.lift(&rig.data, feet, stand) - lift) * ready;
            }
            feet.plant(&rig.data.joints, clip, &mut drawn, lift);
            // a mod's own clip keys the foot in the costume's own frame: its binds' turn undone (B563)
            let own = |c: &Clip| rig.data.own(c) as u8 as f32;
            let u = match over {
                Some((other, _, w)) => own(clip) + (own(other) - own(clip)) * w,
                None => own(clip),
            };
            feet.unturn(&rig.data.joints, &mut drawn, u);
        }
        // a mod's off hand holds the racket's head where its donor's does (looks only), after the serve has turned into
        // the stance, which it holds too: before, the stance came in with the off arm as animated and snapped onto
        // the racket when the stance's own clip took over
        if let Some(grip) = &rig.data.grip {
            // the racket turns in the hand about its own handle, not the joint's axis beside it, which swung the
            // handle through the palm; at the joint's rest turn (every clip but the twirl) nothing moves
            if let Some(r) = rig.data.joint("Racket").filter(|&r| r < drawn.len()) {
                let rest = &rig.data.joints[r].rest;
                let o = rest.scale * grip.handle;
                let turned = drawn[r].0 * o;
                drawn[r].1 += rest.rotation * o - turned;
            }
            // every take of a mod's clip is its own (`re_gu.4` as `re_gu`): the hold left its hands where they meet
            let own = |c: &Clip| rig.data.own(c) as u8 as f32;
            let mine = match over {
                Some((other, _, w)) => own(clip) + (own(other) - own(clip)) * w,
                None => own(clip),
            };
            hold_head(&rig.data, grip, &mut drawn, 1.0 - mine, &mut c.held, now.delta_secs() * 60.0 / GRIP_EASE);
        }
        if !c.from.is_empty() {
            let w = (((time.elapsed_secs_f64() - c.eased) * tps) as f32 + time.overstep_fraction()) / c.ease;
            let w = w.min(1.0);
            let w = w * w * (3.0 - 2.0 * w);
            // eased out as the gap from the new motion's first pose drawn, so that motion moves from the start (from
            // the old pose held still, the body stopped dead for a few frames at each hand-off)
            if !c.from_offset {
                for (o, d) in c.from.iter_mut().zip(&drawn) {
                    *o = ((o.0 * d.0.inverse()).normalize(), o.1 - d.1);
                }
                c.from_offset = true;
            }
            for (d, &(q, v)) in drawn.iter_mut().zip(&c.from) {
                *d = ((Quat::IDENTITY.slerp(q, 1.0 - w) * d.0).normalize(), d.1 + v * (1.0 - w));
            }
            if w >= 1.0 {
                c.from.clear();
            }
        }
        // a mod's own post-point reaction turns as far as the donor's does, at once
        if !own_facing
            && let (Some(turn), Some(r)) = (rig.data.reaction_turn(motion.id, new), rig.data.joint("Bip01"))
            && let Some(d) = drawn.get_mut(r)
        {
            *d = (turn * d.0, turn * d.1);
        }
        // `HST_POSE_LOG=1`: each figure's drawn frame on stderr (B701's journal scripts read it)
        if *POSE_LOG {
            let mut w: Vec<Mat4> = Vec::with_capacity(drawn.len());
            for (j, joint) in rig.data.joints.iter().enumerate() {
                let (q, t) = drawn.get(j).copied().unwrap_or((joint.rest.rotation, joint.rest.translation));
                let l = Mat4::from_scale_rotation_translation(joint.rest.scale, q, t);
                let m = joint.parent.map_or(l, |p| w[p] * l);
                w.push(m);
            }
            let pos = |n: &str| rig.data.joint(n).map_or(Vec3::ZERO, |j| w[j].w_axis.truncate());
            let (h, r, p) = (pos("Bip01Head"), pos("Racket"), pos("Bip01Pelvis"));
            let (wt, wr) = joints.get(root).map(|t| (t.translation, t.rotation.to_euler(EulerRot::YXZ).0)).unwrap_or_default();
            let ew = if c.from.is_empty() { -1.0 } else { ((time.elapsed_secs_f64() - c.eased) * tps) as f32 + time.overstep_fraction() };
            eprintln!(
                "POSE {root:?} t={:.4} fx={:.4} id={:#x} sets={} a={a:.2} b={b:.2} f={f:.3} ready={ready:.3} ease={ew:.2} mix={:?} at=({:.4},{:.4},{:.4}) yaw={wr:.4} head=({:.4},{:.4},{:.4}) racket=({:.4},{:.4},{:.4}) pelvis=({:.4},{:.4},{:.4})",
                now.elapsed_secs_f64(),
                time.elapsed_secs_f64() + time.overstep_fraction() as f64 / tps,
                motion.id,
                motion.sets,
                motion.mix,
                wt.x, wt.y, wt.z, h.x, h.y, h.z, r.x, r.y, r.z, p.x, p.y, p.z
            );
        }
        let untwisted = untwist_thighs(&rig.data, &drawn);
        for (j, joint) in rig.data.joints.iter().enumerate() {
            let (Ok(mut tf), Some(&(rotation, translation))) = (joints.get_mut(rig.joints[j]), drawn.get(j)) else { continue };
            let (rotation, translation) = untwisted.iter().find(|u| u.0 == j).map_or((rotation, translation), |u| u.1);
            tf.set_if_neq(Transform { translation, rotation, scale: joint.rest.scale });
        }
        c.drawn = drawn;
    }
    let now = *frame;
    cache.retain(|_, c| c.frame == now);
}

/// B676b: the thighs' skin keeps only `thigh_twist` of their animated roll (`hst_sim::pose::untwist_thigh`), while
/// the calf and everything below stay where the pose `drawn` puts them: each thigh's new local, and its children's
/// turned back by as much. Empty when the character draws its thighs as animated. Kept out of `drawn` (the pose an
/// ease starts from), so it's always worked out from the animated thigh.
fn untwist_thighs(data: &CharacterData, drawn: &[(Quat, Vec3)]) -> Vec<(usize, (Quat, Vec3))> {
    let mut out = Vec::new();
    if data.thigh_twist == 1.0 || drawn.len() != data.joints.len() {
        return out;
    }
    // the game's row-vector local: its rows are our rotation matrix's columns
    let rows = |q: Quat| {
        let m = Mat3::from_quat(q);
        [m.x_axis, m.y_axis, m.z_axis].map(|r| [r.x, r.y, r.z, 0.0])
    };
    for side in ["Bip01RThigh", "Bip01LThigh"] {
        let Some(j) = data.joint(side) else { continue };
        let (q, t) = drawn[j];
        let [l0, l1, l2] = rows(q);
        let [r0, r1, r2] = rows(data.joints[j].rest.rotation);
        let m = hst_sim::pose::untwist_thigh(&[l0, l1, l2, [0.0, 0.0, 0.0, 1.0]], &[r0, r1, r2, [0.0, 0.0, 0.0, 1.0]], data.thigh_twist);
        let col = |r: [f32; 4]| Vec3::new(r[0], r[1], r[2]);
        let new = Quat::from_mat3(&Mat3::from_cols(col(m[0]), col(m[1]), col(m[2]))).normalize();
        let back = (new.inverse() * q).normalize();
        out.push((j, (new, t)));
        for (k, _) in data.joints.iter().enumerate().filter(|(_, x)| x.parent == Some(j)) {
            let (qk, tk) = drawn[k];
            out.push((k, ((back * qk).normalize(), back * tk)));
        }
    }
    out
}

/// `animate`'s per-character state: the two poses last sampled (each joint's rotation and translation), the arm
/// IK's turns for this tick, and the face it last wrote.
#[derive(Default)]
pub struct Posing {
    /// The last motion set, and where the rig stood last frame.
    last: usize,
    at: Option<Vec3>,
    poses: [(Option<PoseKey>, Vec<(Quat, Vec3)>); 2],
    /// The crossfade's weight, outgoing time and hold this tick and the one before (when the fixed clock, and the
    /// set, saw it), for drawing between them.
    mix_now: Option<(f32, f32, bool)>,
    /// The arm IK's turns the tick before this one and this one's, and when the fixed clock saw them.
    arm_then: Vec<(usize, Quat)>,
    arm_now: Vec<(usize, Quat)>,
    arm_at: f64,
    /// A dive's turned racket the tick before this one and this one's (`Motion::racket`, as drawn rotations).
    racket_then: Option<Quat>,
    racket_now: Option<Quat>,
    mix_then: Option<(f32, f32, bool)>,
    mix_at: f64,
    mix_sets: u32,
    arm: Option<(([[f32; 4]; 4], u32, usize), Vec<(usize, Quat)>)>,
    face: Option<(usize, u32, Option<(usize, u32)>, u32)>,
    /// A line's mouth (its mouth targets, vowel, openness) last made, how much of it is over the clip's mouth now
    /// (eased by [`TALK_EASE`] both ways) and when that was.
    talked: Option<(Arc<[usize]>, usize, f32)>,
    talk_mix: f32,
    talk_at: f64,
    frame: u32,
    /// This frame's drawn pose (each joint's rotation and translation), kept for its allocation.
    drawn: Vec<(Quat, Vec3)>,
    /// A mod's [`Feet::lift`] averaged over each clip it has played (by the clip's address, as [`PoseKey`]).
    lifts: HashMap<usize, f32>,
    /// The motion set last drawn (`Motion::sets`), whether its clip is the mod's own, and the pose a clip eases in
    /// from ([`EASE_IN`]) since the fixed clock's `eased`.
    sets: u32,
    own: bool,
    from: Vec<(Quat, Vec3)>,
    /// `from` turned into its gap from the first pose drawn after the set (see `animate`).
    from_offset: bool,
    eased: f64,
    /// The ease's length in frames.
    ease: f32,
    /// When the fixed clock last saw a new set, and the standing pose a serve's follow-through turns into.
    set_at: f64,
    ready: Vec<(Quat, Vec3)>,
    /// How far the serve's tail had turned into the stance last frame, and (B701) the stand set after a serve with
    /// the frames its drawn time runs on from its own clock.
    ready_w: f32,
    stand_on: Option<(u32, f32)>,
    /// How far [`hold_head`] has the off hand on the racket, eased towards where it wants it.
    held: f32,
    /// The head look's turn as drawn, eased towards the match's (see [`HEAD_EASE`]).
    head: Quat,
}

/// Frames a mod's own clip takes to ease in from the pose before it, and the clip after it out of it, where the game
/// cuts straight between them.
// ponytail: picked by eye, not the source game's blend
const EASE_IN: f32 = 10.0;

/// Frames a rig with spring hair takes to ease back into standing or running after a reaction or an emote.
// ponytail: picked by eye
const SETTLE_EASE: f32 = 20.0;

/// Frames the off hand takes to go onto the racket or off it ([`hold_head`]), where a clip changes or the donor's
/// hand leaves the head in a frame or two: at once, the arm jumped up to 90° in a frame.
// ponytail: picked by eye
const GRIP_EASE: f32 = 6.0;

/// Seconds a line's mouth takes to take over from the clip's, and to give it back.
const TALK_EASE: f64 = 0.15;

/// `HST_POSE_LOG` set: `animate` logs each figure's motion, clock, blends and head/racket/pelvis per drawn frame (B701).
static POSE_LOG: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("HST_POSE_LOG").is_ok());

/// Frames the serve's end pose takes to ease into standing or running (see `animate`).
// ponytail: picked by eye; the original has only its 8-frame crossfade
const SERVE_EASE: f32 = 10.0;

/// Seconds the drawn head look takes to close ~63% of the way to the match's turn. Drawing only: body hits read the
/// match's exact head.
// ponytail: picked by eye; the original draws its 7°-a-tick steps and snaps raw
const HEAD_EASE: f32 = 0.15;

/// The serve clip's times (frames) its follow-through turns into the ready stance between: from just after the
/// swing until the racket would have come round behind the back.
// ponytail: picked by eye on Carol's serve
const SERVE_READY: (f32, f32) = (22.0, 44.0);

/// A game row-matrix rotation as the drawn joint rotation (a rotation key is the conjugate of the joint's).
fn drawn_turn(m: [[f32; 4]; 4]) -> Quat {
    let [x, y, z, w] = hst_sim::quat::from_matrix(&m);
    Quat::from_xyzw(-x, -y, -z, w).normalize()
}

/// `clip` at time `t` into `out` (each joint's rotation and translation): unkeyed joints at rest.
pub(crate) fn pose_at(joints: &[Joint], clip: &Clip, t: f32, out: &mut Vec<(Quat, Vec3)>) {
    out.clear();
    out.extend(joints.iter().map(|j| (j.rest.rotation, j.rest.translation)));
    for (k, track) in clip.tracks.iter().enumerate() {
        let Some(o) = out.get_mut(track.node) else { continue };
        let (rot, pos) = clip.sample_drawn(k, t);
        // a rotation key is the conjugate of the joint's local rotation
        if let Some([x, y, z, w]) = rot {
            o.0 = Quat::from_xyzw(-x, -y, -z, w).normalize();
        }
        if let Some(p) = pos {
            o.1 = Vec3::from(p);
        }
    }
}

/// What a sampled pose depends on: the character, the clip and its time, and the crossfade's clip, time and weight.
#[derive(Clone, Copy, PartialEq)]
struct PoseKey {
    data: usize,
    clip: usize,
    t: u32,
    over: Option<(usize, u32, u32)>,
}

impl PoseKey {
    fn new(data: &Arc<CharacterData>, clip: &Clip, t: f32, over: Option<(&Clip, f32, f32)>) -> PoseKey {
        let id = |c: &Clip| c as *const Clip as usize;
        PoseKey { data: Arc::as_ptr(data) as usize, clip: id(clip), t: t.to_bits(), over: over.map(|(c, t, w)| (id(c), t.to_bits(), w.to_bits())) }
    }
}

impl Posing {
    /// The slots holding the poses for the two ends' keys, sampling any missing one into a slot the other end
    /// isn't using.
    fn ends(&mut self, data: &CharacterData, keys: [PoseKey; 2], clip: &Clip, over: [Option<(&Clip, f32, f32)>; 2]) -> [usize; 2] {
        let mut at = keys.map(|k| self.poses.iter().position(|p| p.0 == Some(k)));
        for e in 0..2 {
            if at[e].is_none() {
                // the slot the other end doesn't hold (both free: the first)
                let s = match at[1 - e] {
                    Some(o) => 1 - o,
                    None => e,
                };
                self.sample(s, data, keys[e], clip, over[e]);
                at[e] = Some(s);
                if keys[0] == keys[1] {
                    at[1 - e] = Some(s);
                }
            }
        }
        at.map(|s| s.unwrap())
    }

    /// [`Feet::steady`] for `clip`, worked out once.
    fn lift(&mut self, data: &CharacterData, feet: &Feet, clip: &Clip) -> f32 {
        *self.lifts.entry(clip as *const Clip as usize).or_insert_with(|| feet.steady(data, clip))
    }

    /// Sample `clip` at the key's time into slot `s`: unkeyed joints at rest, the crossfade mixed over.
    fn sample(&mut self, s: usize, data: &CharacterData, key: PoseKey, clip: &Clip, over: Option<(&Clip, f32, f32)>) {
        let (slot, out) = &mut self.poses[s];
        *slot = Some(key);
        pose_at(&data.joints, clip, f32::from_bits(key.t), out);
        // ponytail: an unkeyed base track mixes from the rest pose (the game's from whatever its node last held)
        if let Some((other, t, w)) = over {
            for (k, track) in other.tracks.iter().enumerate().take(23) {
                let Some(o) = out.get_mut(track.node) else { continue };
                let (rot, pos) = other.sample_drawn(k, t);
                let r = o.0;
                let (q, p) = hst_sim::motion::mix(([-r.x, -r.y, -r.z, r.w], o.1.into()), (rot.unwrap_or([-r.x, -r.y, -r.z, r.w]), pos.unwrap_or(o.1.into())), w);
                if rot.is_some() {
                    o.0 = Quat::from_xyzw(-q[0], -q[1], -q[2], q[3]).normalize();
                }
                if pos.is_some() {
                    o.1 = Vec3::from(p);
                }
            }
        }
    }

    /// The contact IK's turn of each arm joint this tick (slerped from none by its weight).
    fn arm(&mut self, rig: &Rig, arm: Option<([[f32; 4]; 4], f32)>) {
        let Some((quats, w)) = arm else { return };
        let key = (quats, w.to_bits(), Arc::as_ptr(&rig.data) as usize);
        if self.arm.as_ref().is_none_or(|(a, _)| *a != key) {
            let turns = ["Bip01RHand", "Bip01RForearm", "Bip01RUpperArm", "Bip01LUpperArm"]
                .iter()
                .zip(quats)
                .filter_map(|(name, q)| {
                    let j = rig.data.joint(name)?;
                    let [x, y, z, w] = hst_sim::quat::slerp([0.0, 0.0, 0.0, 1.0], q, w);
                    Some((j, Quat::from_xyzw(-x, -y, -z, w).normalize()))
                })
                .collect();
            self.arm = Some((key, turns));
        }
    }

    /// The face: each bound track's weight at the face clock's last sampled time (unbound targets 0), written when
    /// the face or its time changed.
    // ponytail: the key cursor restarts from 0 each sample; the game walks from the last key, ≤1 ulp apart after a wrap
    fn face(
        &mut self,
        rig: &Rig,
        motion: &Motion,
        talk: Option<&Talk>,
        now: f64,
        weights: &mut Mut<bevy::mesh::morph::MorphWeights>,
    ) {
        // a mod's clip with a face of its own plays it on the clip's clock instead of the donor's
        let own = rig.data.drawn_face(motion.id, motion.sets);
        let (face, t) = match own {
            Some(f) => (Some(f), motion.drawn.sampled),
            None => (rig.data.faces.get(&motion.face), motion.face_clock.sampled),
        };
        // a take keyed to its own line (`drawn_voice`) whose face moves the mouth was animated to it: its mouth stays
        let synced = own.is_some_and(|f| talk.is_some_and(|t| f.moves(&t.mouths))) && rig.data.drawn_voice(motion.id, motion.sets).is_some();
        let shape = talk.filter(|_| !synced).and_then(|t| Some((t, t.at(now)?)));
        // the line's mouth eases over the clip's and back instead of cutting (a line through, cut, or synced)
        if let Some((t, (vowel, open))) = shape {
            self.talked = Some((t.mouths.clone(), vowel, open));
        }
        if self.talk_mix == 0.0 {
            self.talk_at = now;
        }
        let step = ((now - self.talk_at).max(0.0) / TALK_EASE) as f32;
        self.talk_at = now;
        self.talk_mix = if shape.is_some() { (self.talk_mix + step).min(1.0) } else { (self.talk_mix - step).max(0.0) };
        if self.talk_mix == 0.0 {
            self.talked = None;
        }
        let key = (
            Arc::as_ptr(&rig.data) as usize ^ own.map_or(motion.face, |f| f as *const Face as usize),
            t.to_bits(),
            self.talked.as_ref().map(|s| (s.1, s.2.to_bits())),
            self.talk_mix.to_bits(),
        );
        if self.face == Some(key) {
            return;
        }
        self.face = Some(key);
        let w = weights.weights_mut();
        w.fill(0.0);
        if let Some(face) = face {
            face.weights(hst_sim::ps2::mul(t, 80.0), w);
        }
        if let Some((mouths, vowel, open)) = &self.talked {
            let mix = self.talk_mix;
            for &m in mouths.iter() {
                if let Some(x) = w.get_mut(m) {
                    *x *= 1.0 - mix;
                }
            }
            if let Some(x) = w.get_mut(*vowel) {
                *x += open * mix;
            }
        }
    }
}

/// The eyes' texture offset (`.UVA`) of every rig but the inspect previews (they hold their own clock): the face's
/// UV tracks at the UV clock's sampled time, on the parts whose palette holds their node (`inspect::part_uv`).
pub fn uv_offsets(
    rigs: Query<(Entity, &Rig, &Motion), Without<crate::inspect::UvClock>>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, &MeshMaterial3d<crate::gs::GsMaterial>)>,
    mut gs: ResMut<Assets<crate::gs::GsMaterial>>,
) {
    for (root, rig, m) in &rigs {
        let d = &rig.data;
        // nothing to bind (the umpire, the court NPCs)
        if d.part_nodes.is_empty() {
            continue;
        }
        let offset = crate::inspect::part_uv(d, m.face, m.uv_clock.sampled);
        for (mesh, mat) in parts.iter_many(children.iter_descendants(root)).flatten() {
            let o = part_of(d, mesh.0.id()).map_or(Vec2::ZERO, |k| offset[k]);
            if gs.get(&mat.0).is_some_and(|g| g.uniform.uv_offset != o) {
                gs.get_mut(&mat.0).unwrap().uniform.uv_offset = o;
            }
        }
    }
}

/// The index in `d.parts` of the part a drawn mesh shows: the part itself, else the shared face a rig's CPU-morphed
/// copy was made from. P138: only meshes that aren't parts ask the morph registry (a lock and a hash every part,
/// every frame, was most of `uv_offsets`' time with mod characters).
fn part_of(d: &CharacterData, mesh: AssetId<Mesh>) -> Option<usize> {
    let find = |id: AssetId<Mesh>| d.parts.iter().position(|p| p.0.id() == id);
    find(mesh).or_else(|| Some(crate::cpu_morph::shared(mesh)).filter(|&s| s != mesh).and_then(find))
}

/// Advance every motion by one game frame, as the game's motion player.
pub fn tick(mut q: Query<(&Rig, &mut Motion)>) {
    for (rig, mut m) in &mut q {
        let length = rig.data.motions.get(&m.id).map_or(0.0, |c| c.length);
        let old = rig.data.motions.get(&(m.fade.id as usize)).map_or(0.0, |c| c.length);
        m.prev = m.clock.sampled;
        m.mix = m.fade.tick(old).map(|w| (w, false));
        m.clock.tick(length);
        if let Some(w) = m.fade.tick_hold() {
            m.mix = Some((w, true));
        }
        let face = rig.data.faces.get(&m.face).map_or(0.0, |f| f.length);
        m.face_clock.tick(face);
        // the UV player's speed always follows the morph player's (set together; the serve's follow-through sets
        // only the face clock's)
        m.uv_clock.speed = m.face_clock.speed;
        let uv = rig.data.faces.get(&m.face).map_or(0.0, |f| f.uv_length);
        m.uv_clock.tick(uv);
        m.drawn_prev = m.drawn.sampled;
        (m.drawn.speed, m.drawn.looping) = (m.clock.speed, m.clock.looping);
        let drawn = rig.data.drawn_take(m.id, m.sets).map_or(0.0, |c| c.length);
        m.drawn.tick(drawn);
    }
}

/// Character viewer (`--character N --motion M`, or `--mod DIR` for a mod's first costume): the character alone at
/// the origin, playing motion M in a loop.
pub fn viewer(app: &mut App) {
    app.insert_resource(Time::<Fixed>::from_hz(60.0)).add_systems(PostStartup, spawn_viewer).add_systems(FixedUpdate, tick).add_systems(Update, animate);
}

/// The disc rackets' head centre in the racket joint's frame.
const HEAD: Vec3 = Vec3::new(0.0, 0.777, 0.0);

/// Where the disc rackets' handle ends up their joint's y axis (the racket hand holds below it).
const THROAT: Vec3 = Vec3::new(0.0, 0.15, 0.0);

/// How far the donor's off hand (its wrist) is from the racket above the handle: from the axis between the throat
/// and the head's centre. B676, from the game's posed nodes: the square stance cradles the head's bottom rim (0.61 up
/// the joint, ~0.1 off the axis), the turned stance holds the throat (0.22 up, ~0.1 off); a free arm is ~0.6 away.
fn off_racket(at: Vec3) -> f32 {
    let y = at.y.clamp(THROAT.y, HEAD.y);
    (at - Vec3::new(0.0, y, 0.0)).length()
}

/// [`Grip`]: bends the off arm (two bones) of `drawn` so the hand is where the donor's would be on the racket, by
/// `weight` (0 leaves it, 1 all the way) and fully only while the donor's hand is within 0.2 of the racket above its
/// handle ([`off_racket`]: on the head or the throat), fading out by 0.3; `on` follows that by at most `step`.
fn hold_head(d: &CharacterData, grip: &Grip, drawn: &mut [(Quat, Vec3)], weight: f32, on: &mut f32, step: f32) {
    let (Some(u), Some(e), Some(h), Some(r)) = (d.joint("Bip01LUpperArm"), d.joint("Bip01LForearm"), d.joint("Bip01LHand"), d.joint("Racket")) else { return };
    if h >= drawn.len() || r >= drawn.len() {
        return;
    }
    let up = |mut k: usize| {
        let mut v = vec![k];
        while let Some(p) = d.joints[k].parent {
            v.push(p);
            k = p;
        }
        v
    };
    // a joint's placement below `top`, on the costume's bones or the donor's
    let down = |path: &[usize], top: Option<usize>, bones: &dyn Fn(usize) -> Vec3| {
        path.iter().take_while(|&&j| Some(j) != top).fold(Transform::IDENTITY, |t, &i| Transform { translation: bones(i), rotation: drawn[i].0, scale: d.joints[i].rest.scale }.mul_transform(t))
    };
    let (hand, racket) = (up(h), up(r));
    let top = hand.iter().find(|j| racket.contains(j)).copied();
    let theirs = |i: usize| grip.bones[i];
    let held = down(&racket, top, &theirs).compute_affine().inverse() * down(&hand, top, &theirs).compute_affine();
    let (_, turn, at) = held.to_scale_rotation_translation();
    *on += (weight * ((0.30 - off_racket(at)) / 0.10).clamp(0.0, 1.0) - *on).clamp(-step, step);
    let w = *on;
    if w <= 0.0 {
        return;
    }
    let mine = |i: usize| drawn[i].1;
    let world = |j: usize| down(&up(j), None, &mine);
    let (wu, we, wh, wr) = (world(u), world(e), world(h), world(r));
    let target = wh.translation.lerp(wr.transform_point(grip.on_racket(at)), w);
    let turn = wh.rotation.slerp(wr.rotation * turn, w);
    // bend the elbow to the reach, then swing the shoulder onto the target
    let (pu, pe, ph) = (wu.translation, we.translation, wh.translation);
    let (a, b) = ((pe - pu).length(), (ph - pe).length());
    // a soft reach: past 90 % of the arm the hand eases towards full stretch and never gets there, as a target at
    // the arm's length (a long racket on short arms) locks the arm straight one frame and bends it 40° the next
    let (c, soft) = ((target - pu).length(), 0.9 * (a + b));
    let c = if c > soft { soft + 0.1 * (a + b) * (1.0 - (-(c - soft) / (0.1 * (a + b))).exp()) } else { c.max((a - b).abs() + 1e-4) };
    let (su, sh) = (pu - pe, ph - pe);
    let want = ((a * a + b * b - c * c) / (2.0 * a * b)).clamp(-1.0, 1.0).acos();
    let bend = Quat::from_axis_angle(su.cross(sh).normalize_or_zero(), want - su.angle_between(sh));
    let swing = Quat::from_rotation_arc((pe + bend * sh - pu).normalize(), (target - pu).normalize());
    let (qu, qe) = (swing * wu.rotation, swing * bend * we.rotation);
    let parent = wu.rotation * drawn[u].0.inverse();
    drawn[u].0 = (parent.inverse() * qu).normalize();
    drawn[e].0 = (qu.inverse() * qe).normalize();
    drawn[h].0 = (qe.inverse() * turn).normalize();
}

/// The viewer's mod folder (`--mod`).
#[derive(Resource)]
pub struct ViewerMod(pub Option<String>);

#[allow(clippy::too_many_arguments)]
fn spawn_viewer(
    mut commands: Commands,
    args: Res<crate::Args>,
    view_mod: Res<ViewerMod>,
    root: Query<Entity, With<crate::GameSpace>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
) {
    let (Some((n, motion)), Ok(root)) = (args.viewer, root.single()) else { return };
    let mut iso = Iso::open(&args.iso).expect("open iso");
    let data = match &view_mod.0 {
        Some(dir) => crate::mods::read(dir.as_ref()).and_then(|m| crate::mods::load(&mut iso, &m, args.outfits.first().copied().unwrap_or(0), &mut meshes, &mut materials, &mut images, &mut bindposes)),
        None => load_disc(&mut iso, n, args.outfits.first().copied().unwrap_or(0), &mut meshes, &mut materials, &mut images, &mut bindposes),
    };
    let data = Arc::new(data.unwrap_or_else(|e| panic!("character: {e}")));
    info!("character {n}: {} joints, {} parts, motions {:?}", data.joints.len(), data.parts.len(), { let mut k: Vec<_> = data.motions.keys().collect(); k.sort(); k });
    let c = spawn(&mut commands, &data, root);
    // `set`, so the motion's face plays too
    let mut m = Motion::default();
    // `HST_TAKE=K`: a mod's K-th further take of the motion (`re_gu.K`), 0 its first
    if let Some(k) = std::env::var("HST_TAKE").ok().and_then(|k| k.parse::<usize>().ok()) {
        let n = data.takes.get(&motion).map_or(0, |t| t.len()) + 1;
        m.sets = (1..u32::MAX).find(|&s| take(s, n) == k.min(n - 1)).unwrap_or(1) - 1;
    }
    m.set(motion, 1.0, true, None, 0);
    commands.entity(c).insert(m);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B697: a seat sits under the body it's drawn with: turned with a mod's own post-point reaction (the root's
    /// `reaction_turn`), not while the rig keeps its own facing (an emote, a menu card).
    #[test]
    fn seat_turns_with_the_reaction() {
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mods/hst-mods/oob_pc12_anya");
        let Ok(m) = crate::mods::read(&dir) else { return eprintln!("no mods/hst-mods/oob_pc12_anya, skipped") };
        let (mut a, mut b, mut c, mut d) = (Assets::default(), Assets::default(), Assets::default(), Assets::default());
        let data = Arc::new(crate::mods::load(&mut iso, &m, 0, &mut a, &mut b, &mut c, &mut d).unwrap());
        // a won-the-game take that sits (`re_gu_set.2`)
        let id = hst_sim::motion::id::WON_GAME as usize;
        let sets = (0..1000).find(|&s| data.drawn_seat(id, s + 1).is_some()).expect("no seated take");
        let turn = data.reaction_turn(id, data.drawn_take(id, sets + 1).unwrap()).unwrap();
        assert!(turn.angle_between(Quat::IDENTITY) > 0.3, "{turn}");
        for own_facing in [false, true] {
            let mut app = App::new();
            app.add_systems(Update, seats);
            let mut motion = Motion { sets, ..default() };
            motion.set(id, 1.0, true, None, 0);
            let root = app.world_mut().spawn_empty().id();
            let rig = {
                let mut q = bevy::ecs::world::CommandQueue::default();
                let mut commands = Commands::new(&mut q, app.world());
                let rig = spawn(&mut commands, &data, root);
                commands.entity(rig).insert(motion);
                if own_facing {
                    commands.entity(rig).insert(OwnFacing);
                }
                q.apply(app.world_mut());
                rig
            };
            app.update();
            app.update();
            let w = app.world_mut();
            let mut q = w.query::<(&ChildOf, &Transform, &Children)>();
            let meshes: Vec<_> = q.iter(w).filter(|(p, ..)| p.parent() == rig).filter(|(.., ch)| ch.iter().any(|c| w.get::<Mesh3d>(c).is_some())).map(|(_, t, _)| t.rotation).collect();
            let [r] = meshes[..] else { panic!("{} seats", meshes.len()) };
            let want = if own_facing { Quat::IDENTITY } else { turn };
            assert!(r.abs_diff_eq(want, 1e-5), "own facing {own_facing}: {r} vs {want}");
        }
    }

    /// B676: a mod's off hand holds wherever its donor's is on the racket. The stock off hands (wrist, in the racket
    /// joint's frame, from the disc clips the game samples alike): Carol's square stance at the head's bottom rim, her
    /// turned stance at the throat, character 10's low stand by the handle's end; Carol's forehand-turned free arm and the serve
    /// stance's tossing hand are off it.
    #[test]
    fn off_hand_on_the_racket() {
        for at in [Vec3::new(-0.041, 0.609, 0.079), Vec3::new(0.052, 0.220, 0.094), Vec3::new(0.0, 0.155, 0.105)] {
            assert!(off_racket(at) <= 0.2, "{at}");
        }
        for at in [Vec3::new(0.787, -0.122, -0.566), Vec3::new(0.300, 0.369, 0.222)] {
            assert!(off_racket(at) >= 0.3, "{at}");
        }
    }
    /// The strongest channel at 0.5 or more wins, the first on a tie; none that strong is neutral.
    #[test]
    fn texture_face_picks_the_strongest_channel() {
        let w = [0.9, 0.5, 0.95, 0.95, 0.2, 0.49];
        assert_eq!(strongest([0, 1, 2, 3].into_iter(), &w), Some(2));
        assert_eq!(strongest([1, 4].into_iter(), &w), Some(0));
        assert_eq!(strongest([5, 4].into_iter(), &w), None);
        assert_eq!(strongest([4, 0, 9].into_iter(), &w), Some(1));
    }

    /// B614: a texture face holds each face two source frames, and a blink within 0.8 s of the last one's start is
    /// skipped for the next strongest face.
    #[test]
    fn texture_face_paces_its_swaps() {
        let face = TextureFace { neutral: default(), channels: vec![(0, default()), (1, default())], blink: Some(0) };
        let mut shown = FaceShown::default();
        let mut at = |w: [f32; 2], t: f32| {
            let x = face.show(&w, &mut shown, t);
            [&face.neutral, &face.channels[0].1, &face.channels[1].1].iter().position(|y| std::ptr::eq(x, *y)).unwrap()
        };
        assert_eq!(at([1.0, 0.0], 0.0), 1, "blink");
        assert_eq!(at([0.0, 0.0], 1.0 / 60.0), 1, "held");
        assert_eq!(at([0.0, 0.0], 4.0 / 60.0), 0, "open again");
        assert_eq!(at([1.0, 0.0], 0.3), 0, "too soon after the last blink");
        assert_eq!(at([1.0, 0.5], 0.3), 2, "the next strongest instead");
        assert_eq!(at([1.0, 0.5], 0.85), 1, "blinks again");
        assert_eq!(at([1.0, 0.0], 1.7), 1, "a held blink stays");
    }

    /// P51: each disc character's parts list only the joints they weight, and skin every vertex (and its per-joint
    /// bounds) to the same rig joints and inverse binds as the whole skeleton's list did. Prints the joints listed.
    /// B676b: character 0's thighs keep their bone axis but lose roll, and the calf below each lands where the
    /// animated thigh puts it; character 1 draws its thighs as animated.
    #[test]
    fn thighs_untwist_and_leave_the_calves() {
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let (mut m, mut t, mut i, mut b) = (Assets::<Mesh>::default(), Assets::<StandardMaterial>::default(), Assets::<Image>::default(), Assets::<SkinnedMeshInverseBindposes>::default());
        for (n, twist) in [(0, 0.5), (1, 1.0)] {
            let c = load_disc_with(&mut iso, n, 0, &mut m, &mut t, &mut i, &mut b, Some(&[0x20])).unwrap();
            assert_eq!(c.thigh_twist, twist);
            let mut drawn = vec![];
            pose_at(&c.joints, &c.motions[&0x20], 10.0, &mut drawn);
            let untwisted = untwist_thighs(&c, &drawn);
            if twist == 1.0 {
                assert!(untwisted.is_empty());
                continue;
            }
            let at = |j: usize| untwisted.iter().find(|u| u.0 == j).unwrap().1;
            let local = |(q, v): (Quat, Vec3)| Mat4::from_rotation_translation(q, v);
            for side in ["R", "L"] {
                let (thigh, calf) = (c.joint(&format!("Bip01{side}Thigh")).unwrap(), c.joint(&format!("Bip01{side}Calf")).unwrap());
                let (old, new) = (drawn[thigh].0, at(thigh).0);
                assert!((old * Vec3::X).dot(new * Vec3::X) > 1.0 - 1e-6, "{side} thigh's axis moved");
                let turned = old.angle_between(new).to_degrees();
                assert!(turned > 1.0, "{side} thigh turned {turned}°");
                let (a, z) = (local(drawn[thigh]) * local(drawn[calf]), local(at(thigh)) * local(at(calf)));
                assert!(a.abs_diff_eq(z, 1e-4), "{side} calf moved: {a} vs {z}");
            }
        }
    }

    #[test]
    fn parts_list_only_their_own_joints() {
        use bevy::mesh::VertexAttributeValues as V;
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let (mut m, mut t, mut i, mut b) = (Assets::<Mesh>::default(), Assets::<StandardMaterial>::default(), Assets::<Image>::default(), Assets::<SkinnedMeshInverseBindposes>::default());
        let (mut whole, mut own) = (0, 0);
        for n in 0..14 {
            let c = load_disc_with(&mut iso, n, 0, &mut m, &mut t, &mut i, &mut b, Some(&[0])).unwrap();
            // the same parts uncompacted, from the same model
            let data = iso.read(&format!("PC/PC{n:02}C00.XB")).unwrap();
            let arc = Archive::parse(&data).unwrap();
            let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("_c00.mdl")).unwrap();
            let model = mdl::parse(&arc.read(e).unwrap()).unwrap();
            let mut full = Assets::<Mesh>::default();
            let raw = skinned_parts(&model, &(0..model.materials.len()).map(|_| Handle::default()).collect::<Vec<Handle<StandardMaterial>>>(), &mut full);
            assert_eq!((raw.len(), c.binds.len()), (c.parts.len(), c.parts.len()), "character {n}");
            for (k, ((p, skin), r)) in c.parts.iter().zip(&c.binds).zip(&raw).enumerate() {
                let (a, z) = (m.get(&p.0).unwrap(), full.get(&r.0).unwrap());
                let (Some(V::Uint16x4(ja)), Some(V::Uint16x4(jz)), Some(V::Float32x4(w))) =
                    (a.attribute(Mesh::ATTRIBUTE_JOINT_INDEX), z.attribute(Mesh::ATTRIBUTE_JOINT_INDEX), a.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT))
                else {
                    panic!()
                };
                assert_eq!(ja.len(), jz.len());
                for v in 0..ja.len() {
                    for s in (0..4).filter(|&s| w[v][s] != 0.0) {
                        assert_eq!(skin.joints[ja[v][s] as usize], jz[v][s] as usize, "character {n} part {k} vertex {v}");
                    }
                }
                let binds = b.get(&skin.binds).unwrap();
                assert!(skin.joints.iter().enumerate().all(|(x, &j)| binds[x] == c.joints[j].inverse_bind));
                let (ba, bz) = (a.skinned_mesh_bounds().unwrap(), z.skinned_mesh_bounds().unwrap());
                assert_eq!(ba.aabbs, bz.aabbs);
                assert!(ba.aabb_index_to_joint_index.iter().zip(&bz.aabb_index_to_joint_index).all(|(x, y)| skin.joints[x.0 as usize] == y.0 as usize));
                (whole, own) = (whole + c.joints.len(), own + skin.joints.len());
            }
        }
        eprintln!("joints listed over every part: {whole} → {own}");
        assert!(own * 2 < whole);
    }

    /// Every character's inspect pose (and its eyes' `.UVA`) binds to its skeleton, and the held frames are the ones the game's inspect
    /// screen held (read live in its motion player for characters 0..7, 12 and 13).
    #[test]
    fn inspect_poses_bind_and_hold_the_games_frames() {
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let mut held = Vec::new();
        for n in 0..14 {
            let data = iso.read(&format!("PC/PC{n:02}C00.XB")).unwrap();
            let arc = Archive::parse(&data).unwrap();
            let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("_c00.mdl")).unwrap();
            let model = mdl::parse(&arc.read(e).unwrap()).unwrap();
            let skeleton = Skeleton { names: model.node_names.clone(), parent: model.node_parent.clone(), rest: model.node_local.clone() };
            let m = disc_motions(&mut iso, n, &skeleton, |name| model.morph_names.iter().position(|m| m == name)).unwrap();
            let pose = &m.motions[&POSE];
            assert!(pose.tracks.len() > 40, "character {n}: {} pose tracks", pose.tracks.len());
            assert!(m.faces.get(&POSE).is_some_and(|f| !f.tracks.is_empty()), "character {n}: no pose face");
            let f = &m.faces[&POSE];
            // the eyes' .UVA binds to a skeleton node for every character with one but 7 (its track names no node)
            assert_eq!(f.uv.is_empty(), n == 7 || n == 13, "character {n}: {} uv tracks", f.uv.len());
            if n == 0 {
                // the held offset, as the game's draw packet for Ashley's eyes carried it on the Items screen
                let (_, ticks, values) = &f.uv[0];
                let t = hst_sim::pose::wrap(pose_frame(n, pose.length), f.uv_length, true);
                let v = hst_sim::face::sample(ticks, values, hst_sim::ps2::mul(t, 80.0), &mut 0, true);
                assert_eq!([v[0].to_bits(), v[1].to_bits()], [0xbca3_d70a, 0x3ca3_d70a]);
                // B144: the held frame's face smiles open (joy_mouth 1), as the select's baked and live cards draw it
                let mut t = hst_sim::motion::Clock { time: pose_frame(n, pose.length), sampled: 0.0, speed: 0.0, looping: false, hold: None };
                t.tick(f.length);
                let joy = f.tracks.iter().find(|tr| model.morph_names[tr.0].ends_with("joy_mouth")).unwrap();
                assert_eq!(hst_sim::face::sample(&joy.1, &joy.2, hst_sim::ps2::mul(t.sampled, 80.0), &mut 0, false)[0], 1.0);
            }
            held.push(pose_frame(n, pose.length));
        }
        assert_eq!(held[..8], [69.0, 61.0, 0.0, 62.0, 0.0, 66.0, 0.0, 57.0]);
        assert_eq!((held[12], held[13]), (0.0, 64.0));
    }

    /// B676c1: a racket on a mirrored (left-handed) body is drawn unmirrored, at its joint; a right-hander's is left
    /// alone.
    #[test]
    fn rackets_draw_unmirrored() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::transform::TransformPlugin))
            .add_systems(PostUpdate, unmirror_rackets.after(bevy::transform::TransformSystems::Propagate));
        let racket = |app: &mut App, hand: f32| {
            let body = app.world_mut().spawn(Transform::from_scale(Vec3::new(hand, 1.0, 1.0)).with_translation(Vec3::new(1.0, 0.0, 2.0))).id();
            let joint = app.world_mut().spawn((Transform::from_xyz(0.1, 0.2, 0.3).with_rotation(Quat::from_rotation_z(0.7)), ChildOf(body))).id();
            (joint, app.world_mut().spawn((Transform::default(), RacketPart, ChildOf(joint))).id())
        };
        let (lefty, righty) = (racket(&mut app, -1.0), racket(&mut app, 1.0));
        app.update();
        for ((joint, part), sign) in [(lefty, -1.0), (righty, 1.0)] {
            let at = |e: Entity| *app.world().get::<GlobalTransform>(e).unwrap();
            let (j, p) = (at(joint), at(part));
            assert!(p.affine().matrix3.determinant() > 0.0);
            assert_eq!(p.translation(), j.translation());
            assert!((p.affine().matrix3.x_axis - sign * j.affine().matrix3.x_axis).length() < 1e-6);
            assert_eq!(app.world().get::<Transform>(part).unwrap().scale.x, sign);
        }
    }
}

#[cfg(test)]
mod uv_tests {
    use super::*;

    /// The doubles team reactions' faces (`PCDATA/PCCG0.XB` `MtGrl/pcNN`): the winners' at `TEAM` + k, the losers'
    /// `_2` take five on, for the sets each character has files for (the game's face list after the first 0x30).
    #[test]
    fn team_reactions_have_faces() {
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        for n in 0..14 {
            let data = iso.read(&format!("PC/PC{n:02}C00.XB")).unwrap();
            let arc = Archive::parse(&data).unwrap();
            let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("_c00.mdl")).unwrap();
            let model = mdl::parse(&arc.read(e).unwrap()).unwrap();
            let skeleton = Skeleton { names: model.node_names.clone(), parent: model.node_parent.clone(), rest: model.node_local.clone() };
            let m = disc_motions(&mut iso, n, &skeleton, |name| model.morph_names.iter().position(|m| m == name)).unwrap();
            let sets: &[usize] = match n {
                5 => &[0, 1, 3, 4],
                7 | 11 => &[3, 4],
                _ if n & 1 == 0 => &[0, 1, 2, 3, 4],
                _ => &[2, 3, 4],
            };
            let mut want: Vec<usize> = sets.iter().flat_map(|k| [0x30 + k, 0x35 + k]).collect();
            want.sort();
            let mut got: Vec<usize> = m.faces.iter().filter(|(id, f)| (0x30..POSE).contains(*id) && !f.tracks.is_empty()).map(|(&id, _)| id).collect();
            got.sort();
            assert_eq!(got, want, "character {n}");
            // co02_f's eyes (`.UVA`, both takes; character 8's `_2` names no node, so it never plays) for those with the set but 5
            let uv = [0x31, 0x36].map(|id| m.faces.get(&id).is_some_and(|f| !f.uv.is_empty() || !f.uv_unbound.is_empty()));
            assert_eq!(uv, [n & 1 == 0 && n != 5; 2], "character {n}");
        }
    }

    /// The match motions that carry a bound `.UVA`: the point reactions 0x2c..0x2f for some characters, and nearly
    /// every motion of character 3's (stance, run, strokes, whiffs, reactions); the motion setter restarts the UV clock with the face's, and it holds at the `.UVA`'s end.
    #[test]
    fn match_reactions_play_the_eyes_uva() {
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let mut with = Vec::new();
        for n in 0..14 {
            let data = iso.read(&format!("PC/PC{n:02}C00.XB")).unwrap();
            let arc = Archive::parse(&data).unwrap();
            let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("_c00.mdl")).unwrap();
            let model = mdl::parse(&arc.read(e).unwrap()).unwrap();
            let skeleton = Skeleton { names: model.node_names.clone(), parent: model.node_parent.clone(), rest: model.node_local.clone() };
            let m = disc_motions(&mut iso, n, &skeleton, |name| model.morph_names.iter().position(|m| m == name)).unwrap();
            let mut ids: Vec<usize> = m.faces.iter().filter(|(id, f)| **id < 0x30 && !f.uv.is_empty()).map(|(&id, _)| id).collect();
            ids.sort();
            with.extend(ids.into_iter().map(|id| (n, id)));
            if n == 1 {
                let f = &m.faces[&0x2e];
                let mut mo = Motion::default();
                mo.set(0x00, 1.0, true, None, 0);
                mo.set(0x2e, 1.0, false, None, 1);
                assert_eq!(mo.uv_clock, mo.face_clock);
                for _ in 0..1000 {
                    mo.uv_clock.tick(f.uv_length);
                }
                assert_eq!(mo.uv_clock.sampled, f.uv_length, "held at the end");
            }
        }
        let chris = [0, 1, 2, 16, 17, 18, 19, 20, 21, 22, 23, 26, 27, 28, 29, 31, 39, 40, 41, 42, 44, 45, 46, 47];
        let mut want = vec![(1, 44), (1, 46), (2, 44), (2, 46)];
        want.extend(chris.map(|id| (3, id)));
        want.extend([(4, 46), (6, 44), (8, 44), (8, 45), (8, 46), (8, 47), (10, 44), (10, 45), (10, 46), (12, 46)]);
        assert_eq!(with, want);
    }
}


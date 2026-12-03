//! B870: the stock back-hair chain kept outside the body (research/journal/2026-12-03-b870-hair-chain/SPEC.md).
//! A few disc characters carry a chain of hair bones down their back (`BoneCCnn`, CC the character, nn 01…05). Each
//! drawn frame, after the pose, the chain goes back to rest and is then bent so each tested joint sits outside a
//! rounded shape along the player's back: a line from just behind the head down to the pelvis, a sphere around its
//! top. No state, no gravity, no spring: a fresh geometric push-out of the posed skeleton every frame. Looks only: it
//! never touches the sim. Mod characters' hair is `spring.rs`'s; this is the disc characters' own step.

use bevy::prelude::*;

use crate::character::{CharacterData, Motion, Rig};

/// Per character with a chain: (character, back offset of the line's top below the head, radius at the first and
/// at the last tested joint), in the skeleton's units.
const SHAPES: [(usize, f32, f32, f32); 4] = [
    (0, 0.10, 0.11, 0.11),
    (2, 0.08, 0.11, 0.11),
    (10, 0.10, 0.12, 0.0),
    (11, 0.18, 0.10, 0.10),
];
/// The back's upper point sits this far behind the Spine2 bone (along minus its z axis).
const UPPER_BACK: f32 = 0.04;
/// How far a joint's sideways offset from the back carries the line along with it.
const SIDE: f32 = 0.05;
/// The first motion of the reactions: from here the characters whose reaction clips key their own hair keep it.
const REACTIONS: usize = 44;
/// The reactions asked for from here on are the team and other non-point reactions.
const OTHER_REACTIONS: usize = 48;

/// A rig's back-hair chain: the bones bent (the last found, the tip, only follows), the bones the body shape
/// comes from, and the character's constants.
#[derive(Component, Clone, Debug)]
pub struct HairChain {
    pub character: usize,
    pub bones: Vec<usize>,
    head: usize,
    spine2: usize,
    pelvis: usize,
    back: f32,
    radius: (f32, f32),
}

/// `data`'s chain, if it is a disc character with one (none for every other, mods included).
pub fn chain(data: &CharacterData) -> Option<HairChain> {
    // a mod's own hair swings on its springs
    if data.noise.as_ref().is_some_and(|c| !c.springs.is_empty()) {
        return None;
    }
    let &(character, back, r0, r1) = SHAPES
        .iter()
        .find(|s| data.joint(&format!("Bone{:02}01", s.0)).is_some())?;
    let found: Vec<usize> = (1..=5)
        .map_while(|i| data.joint(&format!("Bone{character:02}{i:02}")))
        .collect();
    let used = if found.len() >= 2 {
        found.len() - 1
    } else {
        found.len()
    };
    // a disc-body mod drawn bigger keeps the shape around its own body
    let s = data.size;
    Some(HairChain {
        character,
        bones: found[..used].to_vec(),
        head: data.joint("Bip01Head")?,
        spine2: data.joint("Bip01Spine2")?,
        pelvis: data.joint("Bip01Pelvis")?,
        back: back * s,
        radius: (r0 * s, r1 * s),
    })
}

/// Whether `character` keeps its hair as its clip poses it this frame: in its post-point reaction clips (motion
/// `motion`, the reaction asked for `asked`) characters 0 and 2 key the chain themselves, character 0 in the team
/// reactions too; `after_match`: the post-match result phase, where both keep it whatever they play.
pub fn kept(character: usize, motion: usize, asked: usize, after_match: bool) -> bool {
    let both = character == 0 || character == 2;
    if after_match {
        both
    } else if motion < REACTIONS {
        false
    } else if asked >= OTHER_REACTIONS {
        character == 0
    } else {
        both
    }
}

/// The reaction asked for when the clip `motion` plays: a doubles team reaction is only ever drawn in place of a
/// point's won or lost reaction (`hst_sim::motion::team_reaction`), so it counts as that point reaction; any other
/// clip is the one asked for.
pub fn asked(motion: usize) -> usize {
    const TEAM: std::ops::Range<usize> = OTHER_REACTIONS..OTHER_REACTIONS + 5;
    if TEAM.contains(&motion) {
        REACTIONS
    } else {
        motion
    }
}

/// Whether the match's post-match result phase is on (set by the match; off outside one), where characters 0 and 2
/// keep the hair as the clip poses it whatever they play.
#[derive(Resource, Default)]
pub struct AfterMatch(pub bool);

pub fn plugin(app: &mut App) {
    app.init_resource::<AfterMatch>();
    app.add_systems(
        Update,
        (
            attach,
            bend.after(crate::character::animate)
                .after(crate::spring::swing)
                .before(crate::noise::draw),
        ),
    );
}

fn attach(mut commands: Commands, rigs: Query<(Entity, &Rig), Added<Rig>>) {
    // HST_NO_HAIR_CHAIN=1: the chain drawn at rest, to compare against
    if std::env::var_os("HST_NO_HAIR_CHAIN").is_some() {
        return;
    }
    for (root, rig) in &rigs {
        if let Some(c) = chain(&rig.data) {
            commands.entity(root).try_insert(c);
        }
    }
}

/// Bend every posed chain (after the clips, before skinning).
pub fn bend(
    rigs: Query<(
        &Rig,
        &HairChain,
        Option<&Motion>,
        Has<crate::shadow::Minor>,
        Option<&Visibility>,
    )>,
    mut joints: Query<&mut Transform>,
    mut locals: Local<Vec<Transform>>,
    after_match: Option<Res<AfterMatch>>,
) {
    let after_match = after_match.is_some_and(|a| a.0);
    for (rig, chain, motion, minor, shown) in &rigs {
        if crate::character::put_away(minor, shown) {
            continue;
        }
        let id = motion.map_or(0, |m| m.id);
        if kept(chain.character, id, asked(id), after_match) {
            continue;
        }
        locals.clear();
        locals.extend(
            rig.joints
                .iter()
                .map(|&e| joints.get(e).copied().unwrap_or_default()),
        );
        let rest: Vec<Transform> = rig.data.joints.iter().map(|j| j.rest).collect();
        let parents: Vec<Option<usize>> = rig.data.joints.iter().map(|j| j.parent).collect();
        solve(chain, &parents, &rest, &mut locals);
        for &j in &chain.bones {
            if let Ok(mut tf) = joints.get_mut(rig.joints[j]) {
                tf.set_if_neq(locals[j]);
            }
        }
    }
}

/// One frame of `chain` on a skeleton (`parents` before children, `rest` locals, posed `locals`): the chain's
/// bones' locals set to rest, then bent out of the body. Works in the skeleton's own space (the joints' product).
pub fn solve(
    chain: &HairChain,
    parents: &[Option<usize>],
    rest: &[Transform],
    locals: &mut [Transform],
) {
    let n = chain.bones.len();
    for &b in &chain.bones {
        locals[b] = rest[b];
    }
    let mut world: Vec<Mat4> = Vec::with_capacity(locals.len());
    for (j, l) in locals.iter().enumerate() {
        let m = l.to_matrix();
        world.push(parents[j].map_or(m, |p| world[p] * m));
    }
    if n < 3 {
        return;
    }
    let at = |m: &Mat4| m.w_axis.truncate();
    let head = at(&world[chain.head]);
    let spine_z = world[chain.spine2].z_axis.truncate();
    let top = at(&world[chain.spine2]) - UPPER_BACK * spine_z;
    let bottom = at(&world[chain.pelvis]);
    let down = (bottom - top).normalize();
    let side = down.cross(-spine_z).normalize();
    let e = chain.back;
    let mut p: Vec<Vec3> = chain.bones.iter().map(|&b| at(&world[b])).collect();
    for k in 2..n {
        let t = if n < 4 {
            0.0
        } else {
            ((k - 2) as f32 / (n - 3) as f32).max(0.0)
        };
        let r = chain.radius.0 + t * (chain.radius.1 - chain.radius.0);
        // the line down the back, shifted sideways with the joint
        let s = (p[k] - top).dot(side).clamp(-SIDE, SIDE);
        let a = head + s * side + e * down;
        let b = bottom + s * side;
        let y = (b - a).normalize();
        let x = y.cross(p[k] - a).normalize();
        let mut frame = (x, y, x.cross(y).normalize());
        let local = |f: (Vec3, Vec3, Vec3), v: Vec3| {
            let d = v - a;
            Vec3::new(f.0.dot(d), f.1.dot(d), f.2.dot(d) - e)
        };
        if local(frame, p[k]).y <= 0.0 {
            // level with or above the line's top: a sphere around it
            let z = (p[k] - a).normalize();
            let x = (b - a).cross(z).normalize();
            frame = (x, z.cross(x).normalize(), z);
        }
        let pk = local(frame, p[k]);
        // outside (or a joint on the line itself, with no way out): left as it is
        if pk.z >= r || !pk.is_finite() {
            continue;
        }
        // swing the bone above about the frame's x axis so the joint hangs at the radius below the one above
        let q = local(frame, p[k - 1]);
        let d = pk - q;
        let from = (-d.y).atan2(d.z);
        let over = q.z - r;
        let len = d.y.hypot(d.z);
        let lean = if over.abs() < len {
            (over / len).asin()
        } else {
            std::f32::consts::FRAC_PI_2
        };
        let to = -std::f32::consts::FRAC_PI_2 - lean;
        let mut turn = (to - from).rem_euclid(std::f32::consts::TAU);
        if turn > std::f32::consts::PI {
            turn -= std::f32::consts::TAU;
        }
        let spin = Quat::from_axis_angle(frame.0, turn);
        let bone = chain.bones[k - 1];
        let pivot = at(&world[bone]);
        let (scale, rotation, _) = world[bone].to_scale_rotation_translation();
        world[bone] = Mat4::from_scale_rotation_translation(scale, spin * rotation, pivot);
        let parent = parents[bone].map_or(Mat4::IDENTITY, |pa| world[pa]);
        let (_, r_local, _) = (parent.inverse() * world[bone]).to_scale_rotation_translation();
        locals[bone].rotation = r_local.normalize();
        // the bones below follow from their rest locals
        for (i, &j) in chain.bones.iter().enumerate().skip(k) {
            world[j] = world[parents[j].unwrap()] * locals[j].to_matrix();
            p[i] = at(&world[j]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A skeleton in game space (y down, Spine2's z axis +z, so the back is −z): root, pelvis, spine2, head, then the
    /// chain's bones from the head, each `len` along `dir` (in its parent's space).
    fn body(dir: Vec3, len: f32, count: usize) -> (Vec<Option<usize>>, Vec<Transform>, HairChain) {
        let mut parents = vec![None, Some(0), Some(1), Some(2)];
        let mut rest = vec![
            Transform::IDENTITY,
            Transform::from_xyz(0.0, -1.0, 0.0),
            Transform::from_xyz(0.0, -0.4, 0.0),
            Transform::from_xyz(0.0, -0.25, 0.0),
        ];
        for i in 0..count {
            parents.push(Some(3 + i));
            rest.push(Transform::from_translation(if i == 0 {
                Vec3::new(0.0, 0.0, -0.12)
            } else {
                dir * len
            }));
        }
        let chain = HairChain {
            character: 2,
            bones: (4..4 + count).collect(),
            head: 3,
            spine2: 2,
            pelvis: 1,
            back: 0.08,
            radius: (0.11, 0.11),
        };
        (parents, rest, chain)
    }

    fn worlds(parents: &[Option<usize>], locals: &[Transform]) -> Vec<Vec3> {
        let mut w: Vec<Mat4> = Vec::new();
        for (j, l) in locals.iter().enumerate() {
            let m = l.to_matrix();
            w.push(parents[j].map_or(m, |p| w[p] * m));
        }
        w.iter().map(|m| m.w_axis.truncate()).collect()
    }

    /// The test's own measure: the joint's distance out from the line (head + e·down → pelvis) less `e`, or from its top
    /// above it.
    fn out(p: Vec3, w: &[Vec3], c: &HairChain) -> f32 {
        let down = (w[c.pelvis] - (w[c.spine2] - UPPER_BACK * Vec3::Z)).normalize();
        let a = w[c.head] + c.back * down;
        let line = (w[c.pelvis] - a).normalize();
        let d = p - a;
        if d.dot(line) <= 0.0 {
            d.length() - c.back
        } else {
            (d - d.dot(line) * line).length() - c.back
        }
    }

    #[test]
    fn hair_bent_into_the_collar_swings_back_out_to_the_radius() {
        // the chain folds forward (toward +z, into the body) as character 2's rest does
        let (parents, rest, chain) = body(Vec3::new(0.0, 1.0, 0.15).normalize(), 0.1, 4);
        let mut locals = rest.clone();
        solve(&chain, &parents, &rest, &mut locals);
        let w = worlds(&parents, &locals);
        let before = worlds(&parents, &rest);
        for k in 2..4 {
            let p = w[chain.bones[k]];
            assert!(
                out(p, &w, &chain) >= 0.11 - 1e-4,
                "joint {k} still inside: {}",
                out(p, &w, &chain)
            );
            assert!(
                out(before[chain.bones[k]], &before, &chain) < 0.11,
                "joint {k} wasn't inside at rest"
            );
        }
        // the first bone never bends, nor does the chain's root move
        assert_eq!(locals[chain.bones[0]], rest[chain.bones[0]]);
        assert!(w[chain.bones[1]].distance(before[chain.bones[1]]) < 1e-6);
        // a pushed joint lands on the shape, not past it
        let p = w[chain.bones[2]];
        assert!(
            (out(p, &w, &chain) - 0.11).abs() < 1e-3,
            "{}",
            out(p, &w, &chain)
        );
    }

    #[test]
    fn hair_already_outside_is_left_at_rest() {
        let (parents, rest, chain) = body(Vec3::new(0.0, 0.6, -1.0).normalize(), 0.1, 4);
        let mut locals = rest.clone();
        // a posed clip's leftover on the chain goes back to rest
        locals[chain.bones[2]].rotation = Quat::from_rotation_x(0.3);
        solve(&chain, &parents, &rest, &mut locals);
        for &b in &chain.bones {
            assert_eq!(locals[b], rest[b]);
        }
    }

    #[test]
    fn reaction_clips_keep_their_own_hair() {
        // gameplay motions: always bent
        assert!(!kept(0, 0x10, 0, false) && !kept(2, 0x2b, 0, false));
        // point reactions: characters 0 and 2 keep the clip's hair; team reactions: only character 0
        assert!(
            kept(0, 0x2c, 0x2c, false)
                && kept(2, 0x2f, 0x2f, false)
                && !kept(10, 0x2c, 0x2c, false)
        );
        assert!(kept(0, 0x30, 0x30, false) && !kept(2, 0x31, 0x31, false));
        // a team clip drawn for a point's reaction counts as the point reaction
        assert_eq!(asked(0x33), 0x2c);
        assert!(kept(2, 0x33, asked(0x33), false) && kept(0, 0x33, asked(0x33), false));
        assert_eq!(asked(0x2e), 0x2e);
        // after the match both keep it
        assert!(kept(0, 0, 0, true) && kept(2, 0, 0, true) && !kept(11, 0, 0, true));
    }
}

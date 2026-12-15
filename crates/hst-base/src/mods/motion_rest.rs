//! B1087: a mod's motions file is made on one costume and serves them all, keyed by joint name. The `Bip01` skeleton
//! rests alike in every costume, but a costume's own helper joints (hair, cloth, face pieces) need not: a later
//! outfit may number them the other way round, or rest one turned or moved. A key copied as is then turns that joint
//! off its own rest (Allan's hair 144° off the front of his head in every reaction). So a track moves its joint from
//! the motions file's rest pose by what it keys, starting from the costume's own rest; a joint hung from another
//! parent in the costume than in the motions file is another joint, and keeps its rest.

use std::collections::HashMap;

use bevy::math::{Quat, Vec3};
use hst_sim::pose::Skeleton;

/// Each joint of a motions file by name: its rest rotation and translation and its parent's name.
pub(super) struct FileRests(HashMap<String, (Quat, Vec3, Option<String>)>);

/// How a track's keys land on the costume's joint.
pub(super) enum Onto {
    /// Same rest pose: the keys as they are.
    Same,
    /// Another rest pose: each rotation key `k` becomes `k · file⁻¹ · own` (its turn off the file's rest, in the
    /// parent's frame, on the costume's rest), each translation `t` becomes `t − file + own`.
    Moved { file: (Quat, Vec3), own: (Quat, Vec3) },
}

/// Joint names as the loader compares them.
fn clean(n: &gltf::Node) -> String {
    n.name().unwrap_or("").replace(' ', "")
}

impl FileRests {
    pub(super) fn of(doc: &gltf::Document) -> Self {
        let mut parent: HashMap<usize, String> = HashMap::new();
        for n in doc.nodes() {
            for c in n.children() {
                parent.insert(c.index(), clean(&n));
            }
        }
        FileRests(
            doc.nodes()
                .map(|n| {
                    let (t, r, _) = n.transform().decomposed();
                    (clean(&n), (Quat::from_array(r), Vec3::from_array(t), parent.get(&n.index()).cloned()))
                })
                .collect(),
        )
    }

    /// How `joint`'s keys land on costume joint `i` of `sk`; `None`: the costume's joint of that name is another
    /// one (hung from another parent), so the track is left out and it keeps its rest.
    pub(super) fn onto(&self, joint: &str, sk: &Skeleton, i: usize) -> Option<Onto> {
        let Some((r, t, parent)) = self.0.get(joint) else { return Some(Onto::Same) };
        let own_parent = sk.parent[i].map(|p| sk.names[p].as_str());
        if let (Some(a), Some(b)) = (own_parent, parent.as_deref())
            && a != b
        {
            return None;
        }
        let (_, own_r, own_t) = bevy::math::Mat4::from_cols_array_2d(&sk.rest[i]).to_scale_rotation_translation();
        let turned = r.angle_between(own_r) > 1e-3;
        let moved = (*t - own_t).abs().max_element() > 1e-4;
        Some(if turned || moved { Onto::Moved { file: (*r, *t), own: (own_r, own_t) } } else { Onto::Same })
    }
}

impl Onto {
    pub(super) fn rotation(&self, k: [f32; 4]) -> [f32; 4] {
        match self {
            Onto::Same => k,
            Onto::Moved { file, own } => (Quat::from_array(k) * file.0.inverse() * own.0).to_array(),
        }
    }

    pub(super) fn translation(&self, k: [f32; 3]) -> [f32; 3] {
        match self {
            Onto::Same => k,
            Onto::Moved { file, own } => (Vec3::from_array(k) - file.1 + own.1).to_array(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skeleton(rest: bevy::math::Mat4) -> Skeleton {
        Skeleton { names: vec!["Bip01Head".into(), "node12".into()], parent: vec![None, Some(0)], rest: vec![bevy::math::Mat4::IDENTITY.to_cols_array_2d(), rest.to_cols_array_2d()] }
    }

    fn file(r: Quat, t: Vec3, parent: &str) -> FileRests {
        FileRests([("node12".to_string(), (r, t, Some(parent.to_string())))].into_iter().collect())
    }

    /// A key that holds the file's rest holds the costume's own; a turn off it turns the costume's rest alike.
    #[test]
    fn a_key_moves_the_joint_from_its_own_rest() {
        let own = Quat::from_rotation_z(2.5);
        let sk = skeleton(bevy::math::Mat4::from_rotation_translation(own, Vec3::new(-0.256, 0.0, 0.015)));
        let f = file(Quat::from_rotation_y(0.97), Vec3::new(-0.311, 0.0, -0.008), "Bip01Head");
        let onto = f.onto("node12", &sk, 1).unwrap();
        assert!(Quat::from_array(onto.rotation(Quat::from_rotation_y(0.97).to_array())).angle_between(own) < 1e-5);
        let nod = Quat::from_rotation_x(0.3);
        assert!(Quat::from_array(onto.rotation((nod * Quat::from_rotation_y(0.97)).to_array())).angle_between(nod * own) < 1e-5);
        assert!(Vec3::from_array(onto.translation([-0.311, 0.0, -0.008])).distance(Vec3::new(-0.256, 0.0, 0.015)) < 1e-6);
    }

    /// A joint resting alike keeps its keys bit for bit; one hung from another parent is another joint.
    #[test]
    fn same_rest_keeps_keys_and_another_parent_drops_them() {
        let r = Quat::from_rotation_y(0.97);
        let sk = skeleton(bevy::math::Mat4::from_rotation_translation(r, Vec3::X));
        let k = Quat::from_rotation_x(0.4).to_array();
        assert_eq!(file(r, Vec3::X, "Bip01Head").onto("node12", &sk, 1).unwrap().rotation(k), k);
        assert!(file(r, Vec3::X, "Bip01Spine").onto("node12", &sk, 1).is_none());
    }
}

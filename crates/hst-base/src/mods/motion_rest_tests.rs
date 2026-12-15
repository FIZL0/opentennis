//! B1087: one motions file serves every costume, but a costume's own helper joints (hair, cloth, face pieces) may
//! rest in another pose than the same-named joint of the costume the file was made on.

use std::path::Path;

use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::prelude::*;

use super::{load, read};

/// The largest turn (degrees) off its own rest pose that `joint` takes in any frame of any of the costume's own clips.
fn worst_turn(name: &str, costume: usize, joint: &str) -> Option<f32> {
    let mut iso = hst_data::fixture::iso().ok()?;
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mods/hst-mods").join(name);
    let Ok(m) = read(&dir) else {
        eprintln!("no mods/hst-mods/{name}, skipped");
        return None;
    };
    let (mut a, mut b, mut c, mut d) = (Assets::<Mesh>::default(), Assets::<StandardMaterial>::default(), Assets::<Image>::default(), Assets::<SkinnedMeshInverseBindposes>::default());
    let data = load(&mut iso, &m, costume, &mut a, &mut b, &mut c, &mut d).unwrap();
    let j = data.joint(joint).unwrap();
    let rest = data.joints[j].rest.rotation;
    let clips: Vec<_> = data.visual.values().chain(data.takes.values().flatten()).collect();
    assert!(!clips.is_empty(), "{name} {costume}: no clips of its own");
    let mut worst = 0f32;
    for clip in clips {
        for f in 0..clip.length as usize {
            let local = Mat4::from_cols_array_2d(&clip.locals(&data.skeleton, f as f32)[j]);
            let (_, q, _) = local.to_scale_rotation_translation();
            worst = worst.max(q.angle_between(rest).to_degrees());
        }
    }
    Some(worst)
}

/// Allan's later outfits number their hair node the other way round from the outfit his motions were made on: his
/// point-won emote turned the hair 144° on its pivot, off the front of his head. The motions leave it at rest.
#[test]
fn the_hair_stays_at_rest_through_every_emote() {
    for costume in [0, 7] {
        let Some(turn) = worst_turn("fore_pc13_allan", costume, "node12") else { return };
        assert!(turn < 1.0, "fore_pc13_allan costume {costume}: the hair turned {turn}° off its rest");
    }
}

//! B1097: a doubles match starts with the characters picked at the select, on every release's disc: the partner the
//! select put on 1P's team walks on court beside 1P, on the European disc as on the US one.

use super::*;
use crate::{Args, GameSpace};

const EU: &str = "fixtures/discs/SCES-54535.iso";

/// The select's picks, by seat (1P, 2P, 3P, 4P): 1P Kaito with Big Chief as partner, against Kent and Will (left-handed).
const PICKS: [usize; 4] = [3, 7, 9, 11];

/// The match players' characters a doubles setup on `iso` starts with for [`PICKS`] (seat → match player 0, 2, 1, 3,
/// as the select's launch flags and the pads have it), with each one's end, hand and loaded body (joints, motions).
fn line_up(iso: &str) -> Vec<(i32, f32, f32, usize, usize)> {
    let chars: Vec<usize> = [0, 2, 1, 3].map(|seat| PICKS[seat]).to_vec();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(Args { iso: iso.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 1, stage: None, play: true, singles: false, chars, outfits: vec![], viewer: None, sound: None, music: false, umpire: 0, sets: 1, games: 4, pads: None });
    app.init_resource::<Pads>().init_resource::<tick_input::TickPads>();
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.update();
    let g = app.world().resource::<Game>();
    (0..4).map(|i| (g.chars[i], g.players[i].end, g.players[i].hand, g.data[i].joints.len(), g.data[i].motions.len())).collect()
}

#[test]
fn a_doubles_match_starts_with_the_picked_partner_on_every_disc() {
    if !hst_data::fixture::has_iso() {
        return hst_data::fixture::skip("the US disc");
    }
    let us = line_up(hst_data::fixture::ISO_PATH);
    // the US disc: the picks as the select made them, 1P's partner (2P's pick) on 1P's end, the others across the net
    assert_eq!(us.iter().map(|p| p.0).collect::<Vec<_>>(), [3, 9, 7, 11]);
    assert!(us[0].1 == us[2].1 && us[1].1 == us[3].1 && us[0].1 != us[1].1, "teams: 1P with 2P, 3P with 4P: {us:?}");
    assert!(us[3].2 < 0.0 && us[..3].iter().all(|p| p.2 > 0.0), "Will is the left-hander: {us:?}");
    let eu = hst_data::fixture::path(EU);
    if !eu.exists() {
        // not the user's disc: skipped even under HST_REQUIRE_DISC
        return eprintln!("skipped: no {EU}");
    }
    let _turn = super::fifty_hz::EU_DISC.lock().unwrap_or_else(|e| e.into_inner());
    // the European disc: the same four, on the same ends, with the same hands and bodies
    assert_eq!(line_up(&eu.to_string_lossy()), us);
}

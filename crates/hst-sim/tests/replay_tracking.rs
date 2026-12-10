//! B1086: an instant replay's tracking shot never stands on a fixed tracking camera (0xe..=0x10): those hold one
//! spot for the whole replay and miss the play (bug reports 20261210-153355 and -153449). The pair's other camera
//! takes its place, or the moving tracking camera 0x8 (0x9 with more than two players) when the pair has none.

use hst_data::exe::ReplayCameras;
use hst_sim::cutaway::ReplayPicks;

/// The disc's tracking pairs, one per match △ change count (0 = no second camera).
fn picks() -> ReplayPicks {
    ReplayPicks::new(ReplayCameras {
        by_type: std::array::from_fn(|_| vec![0x1d]),
        tracking: [[0x6, 0], [0x14, 0x15], [0x10, 0], [0x8, 0], [0xf, 0]],
        end: [[0x55; 3]; 2],
        serve: [0x5b; 3],
        windows: [(0, 0); 9],
    })
}

#[test]
fn fixed_tracking_cameras_give_way_to_the_moving_one() {
    for players in [2, 4] {
        let moving = if players > 2 { 0x9 } else { 0x8 };
        let mut p = picks();
        let got: Vec<u8> = (0..5).map(|replay| { p.tracking = replay as usize; p.tracking(replay, players) }).collect();
        assert_eq!(got, [0x6, 0x15, moving, moving, moving], "{players} players");
    }
}

#[test]
fn a_fixed_camera_takes_its_pairs_other_one() {
    let mut cams = picks().lists;
    cams.tracking[0] = [0xe, 0x6];
    cams.tracking[1] = [0x7, 0xf];
    cams.tracking[2] = [0xe, 0x10];
    let mut p = ReplayPicks::new(cams);
    let shown: Vec<u8> = [(0, 0), (0, 1), (1, 0), (1, 1), (2, 0), (2, 1)].iter().map(|&(replay, i)| { p.tracking = i; p.tracking(replay, 2) }).collect();
    assert_eq!(shown, [0x6, 0x6, 0x7, 0x7, 0x8, 0x8]);
}

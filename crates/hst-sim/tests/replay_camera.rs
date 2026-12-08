//! The instant replay's shots on the original's own reference frames (`fixtures/replay_frames_s05.bin`,
//! `research/journal/2026-10-13-b172-replay-pivot/scripts/b172_frames.py` from slot 5's match-point replay): fed the recorded frame table, the port's shot
//! puts the eye where the game's camera is. Per vsync: u32 vsync, u8 camera handler +0x51, u32 shot camera +0x114, the frame
//! table (0x79 × 0x40), 0x58 bytes of recorder roles, the camera eye/look/up/fov (0x40).

use hst_data::fixture;
use hst_data::exe::Game;
use hst_sim::cutaway::{M4, Shot, replay_mirror};

const TAB: usize = 9;
const CAM: usize = TAB + 0x79 * 0x40 + 0x58;
const SAMPLE: usize = CAM + 0x40;

fn f(b: &[u8], o: usize) -> f32 {
    f32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn mat(b: &[u8], o: usize) -> M4 {
    std::array::from_fn(|r| std::array::from_fn(|c| f(b, o + 16 * r + 4 * c)))
}

#[test]
fn replay_shots_on_the_games_frames() {
    let dir = std::env::var("HST_FIXTURES").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures").into());
    let (Ok(data), Ok(mut iso)) = (fixture::read(format!("{dir}/replay_frames_s05.bin")), fixture::iso()) else {
        return fixture::skip(format_args!("replay_frames_s05.bin or ISO absent, skipped"));
    };
    let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
    let shots = Game::new(&cnf, &bin).unwrap().camera_shots();
    let (mut shot, mut run): (Option<Shot>, usize) = (None, 0);
    let mut worst = [(0u8, 0.0f32, 0.0f32); 2];
    for s in data.as_chunks::<SAMPLE>().0 {
        // the shot camera's own byte (+0x114) changes at the cut, the handler's (+0x51) some frames later; during
        // 0x38 the former reads 6 (meaning not traced)
        let number = match s[5] {
            6 => s[4],
            n => n,
        };
        if shot.as_ref().is_none_or(|sh| sh.number != number) {
            (shot, run) = (Some(Shot::new(&shots, number, false)), 0);
        }
        let sh = shot.as_mut().unwrap();
        sh.step(|i| mat(s, TAB + i as usize * 0x40));
        run += 1;
        // the game's camera eases in over the first frames of a shot
        if run < 30 {
            continue;
        }
        let v = sh.view();
        let eye = (0..3).map(|i| (v.eye[i] - f(s, CAM + 4 * i)).powi(2)).sum::<f32>().sqrt();
        let look = (0..3).map(|i| (v.rot[2][i] - f(s, CAM + 16 + 4 * i)).powi(2)).sum::<f32>().sqrt();
        let w = &mut worst[(number == 0x53) as usize];
        *w = (number, w.1.max(eye), w.2.max(look));
    }
    eprintln!("worst (shot, eye m, look) {worst:x?}");
    // 0x38 (the recorded pelvis of the winning shot's hitter): on the game's eye
    assert_eq!(worst[0].0, 0x38);
    assert!(worst[0].1 < 0.05 && worst[0].2 < 0.2, "0x38 off the game's camera");
    // 0x53 (the closing shot, the last hitter's head looking at the last bounce): looks the same way
    assert_eq!(worst[1].0, 0x53);
    assert!(worst[1].2 < 0.1, "0x53 looks elsewhere");
}

/// B995: the original's replays forced after every point of slot 5's match (`fixtures/replay_cams_s05.bin`,
/// `research/journal/2026-12-08-b995-replay-camera-ground/scripts/b995_replay_cams.py`). Per vsync: u32 vsync, u8 the
/// camera handler's shot (the shot on screen), u8 the shot camera's own number, three flag bytes, the frame table
/// (0x79 × 0x40) and the camera eye/look/up/fov (0x40).
const B995_TAB: usize = 9;
const B995_CAM: usize = B995_TAB + 0x79 * 0x40;
const B995_SAMPLE: usize = B995_CAM + 0x40;

/// Each replay shot the replay camera runs, fed the game's own frames and orbiting the side `replay_mirror` says,
/// puts the eye where the game's camera is (the median over the shot, past its first 30 frames' ease-in and before
/// its last 6), and never under the court. The shots after the replay (0x61..) are the post-point cut-away's.
#[test]
fn every_replay_shot_on_the_games_frames() {
    let dir = std::env::var("HST_FIXTURES").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures").into());
    let (Ok(data), Ok(mut iso)) = (fixture::read(format!("{dir}/replay_cams_s05.bin")), fixture::iso()) else {
        return fixture::skip(format_args!("replay_cams_s05.bin or ISO absent, skipped"));
    };
    let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
    let shots = Game::new(&cnf, &bin).unwrap().camera_shots();
    // the shot on screen, its first vsync, its port, the eye distance per frame
    let mut cur: Option<(u8, u32, Shot, Vec<f32>)> = None;
    let mut runs = vec![];
    let mut last_v = 0;
    for s in data.as_chunks::<B995_SAMPLE>().0 {
        let v = u32::from_le_bytes(s[..4].try_into().unwrap());
        let number = s[4];
        let cut = v != last_v + 1;
        last_v = v;
        if cut || cur.as_ref().is_none_or(|c| c.0 != number) {
            runs.extend(cur.take());
            if number != 0 && number < 0x61 {
                cur = Some((number, v, Shot::new(&shots, number, replay_mirror(number)), vec![]));
            }
        }
        let Some((n, at, shot, d)) = cur.as_mut() else { continue };
        shot.step(|i| mat(s, B995_TAB + i as usize * 0x40));
        let view = shot.view();
        assert!(view.eye[1] < 0.0, "shot {n:#x} (from vsync {at}) puts the eye under the court: {:?}", view.eye);
        d.push((0..3).map(|i| (view.eye[i] - f(s, B995_CAM + 4 * i)).powi(2)).sum::<f32>().sqrt());
    }
    runs.extend(cur);
    let mut checked = 0;
    for (n, at, _, d) in runs.iter().filter(|r| r.3.len() >= 40) {
        let mut mid = d[30..d.len() - 6].to_vec();
        mid.sort_by(f32::total_cmp);
        let median = mid[mid.len() / 2];
        eprintln!("shot {n:#04x} from vsync {at}: median eye off {median:.2} m");
        // 0x45's eye sits 2.6 m off either way round (journal: not 1:1)
        let most = if (0x26..0x50).contains(n) && *n != 0x45 { 1.5 } else { 2.6 };
        assert!(median < most, "shot {n:#x} from vsync {at} sits {median} m off the game's eye");
        checked += 1;
    }
    assert!(checked >= 40, "only {checked} shots checked");
}

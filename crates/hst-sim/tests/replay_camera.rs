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
                // a replay every point: the cut-away before each turns the side, the replay turns it back, so every
                // replay starts on the same side (`replay_sides_follow_the_cut_aways` checks the alternation)
                cur = Some((number, v, Shot::new(&shots, number, replay_mirror(number, true)), vec![]));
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
        // the closing shot 0x54's eye varies per point, up to 2.35 m off (journal: not 1:1)
        let most = if (0x26..0x50).contains(n) || *n == 0x5a { 1.5 } else { 2.6 };
        assert!(median < most, "shot {n:#x} from vsync {at} sits {median} m off the game's eye");
        checked += 1;
    }
    assert!(checked >= 40, "only {checked} shots checked");
}

/// B1000: which side each shot of a recording in the B995 layout (`HST_CAMS`, from
/// `research/journal/2026-12-08-b995-replay-camera-ground/scripts/b995_replay_cams.py`) orbits: per shot on screen,
/// the median eye distance with the scripted orbit and with it turned the other way. Research aid, run by hand:
/// `HST_CAMS=context/b1000/nat1/cams.bin cargo test -p hst-sim --test replay_camera shot_sides -- --ignored --nocapture`.
#[test]
#[ignore]
fn shot_sides() {
    let (Ok(path), Ok(mut iso)) = (std::env::var("HST_CAMS"), fixture::iso()) else {
        return fixture::skip(format_args!("HST_CAMS or ISO absent, skipped"));
    };
    let data = std::fs::read(path).unwrap();
    let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
    let shots = Game::new(&cnf, &bin).unwrap().camera_shots();
    let samples = data.as_chunks::<B995_SAMPLE>().0;
    let mut start = 0;
    while start < samples.len() {
        let first = u32::from_le_bytes(samples[start][..4].try_into().unwrap());
        let number = samples[start][4];
        let mut end = start + 1;
        while end < samples.len()
            && samples[end][4] == number
            && u32::from_le_bytes(samples[end][..4].try_into().unwrap()) == first + (end - start) as u32
        {
            end += 1;
        }
        let run = &samples[start..end];
        let replay = run[0][6] != 0 || run[0][7] != 0;
        if number != 0 && (number as usize) < shots.len() {
            let median = |mirror: bool| {
                let mut shot = Shot::new(&shots, number, mirror);
                let mut d: Vec<f32> = run
                    .iter()
                    .map(|s| {
                        shot.step(|i| mat(s, B995_TAB + i as usize * 0x40));
                        let v = shot.view();
                        (0..3).map(|i| (v.eye[i] - f(s, B995_CAM + 4 * i)).powi(2)).sum::<f32>().sqrt()
                    })
                    .collect();
                let mut mid = if d.len() >= 40 { d[30..d.len() - 6].to_vec() } else { std::mem::take(&mut d) };
                mid.sort_by(f32::total_cmp);
                mid[mid.len() / 2]
            };
            let (plain, other) = (median(false), median(true));
            // where the shot's subject stands (its frame's place at the cut)
            let subject = shots[number as usize].record[0];
            let at = mat(&run[0], B995_TAB + subject as usize * 0x40)[3];
            let side = if (plain - other).abs() < 0.1 { "either" } else if plain < other { "scripted" } else { "OTHER" };
            println!(
                "vsync {first:6} {} shot {number:#04x} len {:4} scripted {plain:6.2} m other {other:6.2} m  {side:8} subject {subject} at {:6.2} {:6.2}",
                if replay { "replay " } else { "cut-away" },
                run.len(),
                at[0],
                at[2]
            );
        }
        start = end;
    }
}

/// B1000: the side each replay shot orbits follows the post-point cut-aways' alternating side. Two recordings of slot
/// 5's match in the B995 layout, cut-aways included (`b995_replay_cams.py <slot> <frames> <out> <every>`): replays
/// forced on every second point only (`replay_sides_every2_s05.bin`), and none forced, so the one replay is the
/// match point's own (`replay_sides_natural_s05.bin`). The side is kept as the port's director keeps it: each
/// cut-away turns it over and orbits that way, a replay starts on it and turns it over once. Every shot whose side
/// shows (its two sides more than 0.3 m apart) sits nearer the game's eye on the side `replay_mirror` gives (the
/// cut-aways on the director's), median over its gapless frames past the first 30.
#[test]
fn replay_sides_follow_the_cut_aways() {
    let dir = std::env::var("HST_FIXTURES").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures").into());
    let Ok(mut iso) = fixture::iso() else {
        return fixture::skip(format_args!("ISO absent, skipped"));
    };
    let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
    let shots = Game::new(&cnf, &bin).unwrap().camera_shots();
    let cut_away = |n: u8| n >= 0x61 || matches!(n, 0x0c | 0x0d | 0x11);
    let mut files = 0;
    let (mut shown, mut replays) = (0, 0);
    for name in ["replay_sides_every2_s05.bin", "replay_sides_natural_s05.bin"] {
        let Ok(data) = fixture::read(format!("{dir}/{name}")) else { continue };
        files += 1;
        let samples = data.as_chunks::<B995_SAMPLE>().0;
        let vsync = |s: &[u8; B995_SAMPLE]| u32::from_le_bytes(s[..4].try_into().unwrap());
        // the director's side, the side the running replay started on
        let (mut side, mut replay_side, mut in_replay) = (true, false, false);
        let mut start = 0;
        while start < samples.len() {
            let number = samples[start][4];
            // one shot: the same number, through recorder hitches (gaps under a second)
            let mut end = start + 1;
            while end < samples.len() && samples[end][4] == number && vsync(&samples[end]) - vsync(&samples[end - 1]) < 60 {
                end += 1;
            }
            let run = &samples[start..end];
            start = end;
            if number == 0 || (number as usize) >= shots.len() {
                continue;
            }
            let mirror = if cut_away(number) {
                in_replay = false;
                side = !side;
                side
            } else {
                if !in_replay {
                    (in_replay, replay_side, side) = (true, side, !side);
                    replays += 1;
                }
                replay_mirror(number, replay_side)
            };
            // court views' framing isn't ported (P16a); a gapless stretch from the shot's start is measured
            if matches!(number, 0x0c | 0x0d | 0x11) {
                continue;
            }
            let gapless = run.windows(2).position(|w| vsync(&w[1]) != vsync(&w[0]) + 1).map_or(run.len(), |i| i + 1);
            if gapless < 40 {
                continue;
            }
            let median = |mirror: bool| {
                let mut shot = Shot::new(&shots, number, mirror);
                let mut d: Vec<f32> = run[..gapless]
                    .iter()
                    .map(|s| {
                        shot.step(|i| mat(s, B995_TAB + i as usize * 0x40));
                        let v = shot.view();
                        (0..3).map(|i| (v.eye[i] - f(s, B995_CAM + 4 * i)).powi(2)).sum::<f32>().sqrt()
                    })
                    .collect();
                let mut mid = d.split_off(30);
                mid.truncate(mid.len() - 6);
                mid.sort_by(f32::total_cmp);
                mid[mid.len() / 2]
            };
            let (ours, other) = (median(mirror), median(!mirror));
            if (ours - other).abs() > 0.3 {
                shown += 1;
                assert!(ours < other, "{name}: shot {number:#x} from vsync {} sits {ours} m off on our side, {other} m on the other", vsync(&run[0]));
            }
        }
    }
    if files == 0 {
        return fixture::skip(format_args!("replay_sides_*_s05.bin absent, skipped"));
    }
    eprintln!("{shown} shots on the game's side, {replays} replays");
    assert!(shown >= 40 && replays >= 10, "only {shown} shots, {replays} replays checked");
}

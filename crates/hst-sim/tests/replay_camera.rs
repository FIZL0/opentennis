//! The instant replay's shots on the original's own reference frames (`fixtures/replay_frames_s05.bin`,
//! `research/journal/2026-10-13-b172-replay-pivot/scripts/b172_frames.py` from slot 5's match-point replay): fed the recorded frame table, the port's shot
//! puts the eye where the game's camera is. Per vsync: u32 vsync, u8 camera handler +0x51, u32 shot camera +0x114, the frame
//! table (0x79 × 0x40), 0x58 bytes of recorder roles, the camera eye/look/up/fov (0x40).

mod discs;
use hst_data::fixture;
use hst_data::exe::Game;
use hst_sim::cutaway::{CLOSING_RAISED, M4, Shot, closing_step, replay_mirror};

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
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let dir = std::env::var("HST_FIXTURES").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures").into());
        let mut iso = disc.iso();
        let Ok(data) = fixture::read(format!("{dir}/replay_frames_s05.bin")) else {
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
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let dir = std::env::var("HST_FIXTURES").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures").into());
        let mut iso = disc.iso();
        let Ok(data) = fixture::read(format!("{dir}/replay_cams_s05.bin")) else {
            return fixture::skip(format_args!("replay_cams_s05.bin or ISO absent, skipped"));
        };
        let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
        let shots = Game::new(&cnf, &bin).unwrap().camera_shots();
        // the shot on screen, its first vsync, its port, the eye distance per frame
        let mut cur: Option<(u8, u32, Shot, Vec<f32>)> = None;
        let mut runs = vec![];
        let (mut last_v, mut closing) = (0, 0);
        let mut prev: Option<&[u8; B995_SAMPLE]> = None;
        let samples = data.as_chunks::<B995_SAMPLE>().0;
        for (k, s) in samples.iter().enumerate() {
            let v = u32::from_le_bytes(s[..4].try_into().unwrap());
            let number = s[4];
            let cut = v != last_v + 1;
            last_v = v;
            if cut || cur.as_ref().is_none_or(|c| c.0 != number) {
                runs.extend(cur.take());
                // a shot the recorder lost frames of (a gap under a second) isn't measured: it no longer starts at its cut
                let resumed = prev.is_some_and(|p| p[4] == number && v - u32::from_le_bytes(p[..4].try_into().unwrap()) < 60);
                if number != 0 && number < 0x61 && !resumed {
                    // a replay every point: the cut-away before each turns the side, the replay turns it back, so every
                    // replay starts on the same side (`replay_sides_follow_the_cut_aways` checks the alternation)
                    let mut shot = Shot::new(&shots, number, replay_mirror(number, true));
                    // B1003: the closing shots' steps in turn
                    shot.raise(closing_step(closing));
                    if CLOSING_RAISED.contains(&number) {
                        closing += 1;
                    }
                    // B1015: a stroke close-up starts at the swing and circles (and tilts) onto its angle by the hit,
                    // where the ball turns back
                    if (0x24..0x50).contains(&number) {
                        let shown = samples[k..].iter().take_while(|n| n[4] == number).count();
                        let hit = (0..shown.saturating_sub(1)).find(|&j| {
                            let fwd = |s: &[u8]| [0, 4, 8].map(|o| f(s, B995_TAB + 10 * 0x40 + 32 + o));
                            let (a, b) = (fwd(&samples[k + j][..]), fwd(&samples[k + j + 1][..]));
                            a[0] * b[0] + a[1] * b[1] + a[2] * b[2] < 0.0
                        });
                        shot.roll_in(hit.unwrap_or(shown - 1) as i32 + 1);
                    }
                    // the shot starts a frame before it's on screen, where the shot camera's own number turns to it
                    if let Some(p) = prev.filter(|p| !cut && p[5] == number) {
                        shot.step(|i| mat(p, B995_TAB + i as usize * 0x40));
                    }
                    cur = Some((number, v, shot, vec![]));
                }
            }
            prev = Some(s);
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
            // B1003: the closing shots, frames held and stepped higher by turns (0x53..0x55) or turned from their spot
            // toward the ball (0x56, 0x58), sit on the game's eye; B1015: the stroke close-ups, circling onto their angle
            // by the hit, within 0.7 m (those that hand over to the still shot at the hit, 0x37 and 0x4d, sweep with a
            // pitch part the port leaves out); the others within 2.6 m
            let most = if (0x53..=0x5a).contains(n) { 0.2 } else if (0x26..0x50).contains(n) { 0.7 } else { 2.6 };
            assert!(median < most, "shot {n:#x} from vsync {at} sits {median} m off the game's eye");
            checked += 1;
        }
        assert!(checked >= 40, "only {checked} shots checked");
    }
}

/// B1014: the picture's roll (degrees, the right axis's rise) of a camera's down and forward axes.
fn roll(down: [f32; 3], fwd: [f32; 3]) -> f32 {
    let r = [down[1] * fwd[2] - down[2] * fwd[1], down[2] * fwd[0] - down[0] * fwd[2], down[0] * fwd[1] - down[1] * fwd[0]];
    (r[1] / (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt()).clamp(-1.0, 1.0).asin().to_degrees()
}

/// B1014: the replay's close-ups tilt the picture by their roll channel as the game's do (up to 50°: the smash
/// close-ups 0x21..0x23, the stroke close-ups 0x2d..0x47), and the still shot 0x52 starts at the tilt of the
/// close-up before it (`Shot::blend_from`). Main showed them all level.
#[test]
fn replay_close_ups_roll_as_the_games() {
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let dir = std::env::var("HST_FIXTURES").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures").into());
        let mut iso = disc.iso();
        let Ok(data) = fixture::read(format!("{dir}/replay_cams_s05.bin")) else {
            return fixture::skip(format_args!("replay_cams_s05.bin or ISO absent, skipped"));
        };
        let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
        let shots = Game::new(&cnf, &bin).unwrap().camera_shots();
        let game = |s: &[u8]| {
            let v = |o: usize| [f(s, B995_CAM + o), f(s, B995_CAM + o + 4), f(s, B995_CAM + o + 8)];
            roll(v(32), v(16))
        };
        // each shot's frames (a cut or another number starts the next)
        let mut runs: Vec<(u8, Vec<&[u8; B995_SAMPLE]>)> = vec![];
        let mut last_v = 0;
        for s in data.as_chunks::<B995_SAMPLE>().0 {
            let v = u32::from_le_bytes(s[..4].try_into().unwrap());
            if v != last_v + 1 || runs.last().is_none_or(|r| r.0 != s[4]) {
                runs.push((s[4], vec![]));
            }
            last_v = v;
            runs.last_mut().unwrap().1.push(s);
        }
        // per shot: (number, game's roll, ours) by frame; the close-up before the still shot
        let mut out: Vec<(u8, Vec<(f32, f32)>)> = vec![];
        let mut before: Option<Shot> = None;
        for (k, (n, frames)) in runs.iter().enumerate().filter(|r| r.1.0 != 0 && r.1.0 < 0x61) {
            // a shot the recorder lost frames of doesn't start at its cut
            if k > 0 && runs[k - 1].0 == *n {
                continue;
            }
            let mut shot = Shot::new(&shots, *n, replay_mirror(*n, true));
            if *n == hst_sim::cutaway::STILL {
                let Some(b) = before.take() else { continue };
                shot.blend_from(&b, 60);
            } else if (0x24..0x50).contains(n) {
                // a stroke close-up starts at the swing and tilts fully by the hit: where the ball turns back
                let fwd = |s: &[u8]| [0, 4, 8].map(|o| f(s, B995_TAB + 10 * 0x40 + 32 + o));
                let hit = frames.windows(2).position(|w| {
                    let (a, b) = (fwd(&w[0][..]), fwd(&w[1][..]));
                    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] < 0.0
                });
                // a close-up that hands over to the still shot ends at its hit
                shot.roll_in(hit.unwrap_or(frames.len() - 1) as i32 + 1);
            }
            let mut d = vec![];
            for s in frames {
                shot.step(|i| mat(&s[..], B995_TAB + i as usize * 0x40));
                let r = shot.rolled();
                d.push((game(&s[..]), roll(r.rot[1], r.rot[2])));
            }
            before = Some(shot);
            out.push((*n, d));
        }
        let runs = out;
        let mut rolled = 0;
        for (n, d) in runs.iter().filter(|r| r.1.len() >= 20) {
            let mut off: Vec<f32> = d.iter().map(|(g, o)| (g - o).abs()).collect();
            off.sort_by(f32::total_cmp);
            let (median, first) = (off[off.len() / 2], (d[0].0 - d[0].1).abs());
            if d.iter().any(|(g, _)| g.abs() > 5.0) {
                eprintln!("shot {n:#04x}: game's roll {:.1}..{:.1}, median off {median:.2}°, first {first:.2}°", d[0].0, d[d.len() - 1].0);
                rolled += 1;
            }
            if *n == hst_sim::cutaway::STILL {
                // its level-out runs by ticks to the ball's landing (the recording has vsyncs): the start and the way
                assert!(first < 2.0, "the still shot starts {first}° off the game's roll");
                assert!(d.windows(2).all(|w| w[1].1.abs() <= w[0].1.abs() + 1e-3), "the still shot's roll doesn't level out");
            } else {
                assert!(median < 2.0, "shot {n:#x}: roll {median}° off the game's (game, ours: {:?})", &d[..d.len().min(12)]);
            }
        }
        assert!(rolled >= 8, "only {rolled} rolled shots seen");
    }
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
    for disc in discs::present() {
        eprintln!("on {}", disc.name());
        let dir = std::env::var("HST_FIXTURES").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures").into());
        let mut iso = disc.iso();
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
}

/// B1003 research aid: shot `HST_SHOT`'s (hex) record and script, and per showing of it in a recording in the B995
/// layout (`HST_CAMS`) the game's eye and ours, relative to our subject frame, in its axes, every 8th frame. Each
/// shot starts where the shot camera's own number turns to it (a frame before the shot on screen), on the side
/// `HST_MIRROR` (set: turned), the closing shots taking their steps in turn from the recording's start:
/// `HST_CAMS=<abs path> HST_SHOT=54 cargo test -p hst-sim --test replay_camera closing_eyes -- --ignored --nocapture`.
#[test]
#[ignore]
fn closing_eyes() {
    let (Ok(path), Ok(mut iso)) = (std::env::var("HST_CAMS"), fixture::iso()) else {
        return fixture::skip(format_args!("HST_CAMS or ISO absent, skipped"));
    };
    let want = u8::from_str_radix(&std::env::var("HST_SHOT").unwrap_or("54".into()), 16).unwrap();
    let mirror = std::env::var("HST_MIRROR").is_ok();
    let data = std::fs::read(path).unwrap();
    let (cnf, bin) = (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap());
    let shots = Game::new(&cnf, &bin).unwrap().camera_shots();
    let r = &shots[want as usize].record;
    let nz: Vec<String> = r.iter().enumerate().filter(|b| *b.1 != 0).map(|(i, b)| format!("{i:x}:{b:02x}")).collect();
    println!("record {want:#x}: {}", nz.join(" "));
    println!("script {:?}", shots[want as usize].script);
    let samples = data.as_chunks::<B995_SAMPLE>().0;
    let vsync = |s: &[u8; B995_SAMPLE]| u32::from_le_bytes(s[..4].try_into().unwrap());
    let (mut start, mut closing) = (0, 0);
    while start < samples.len() {
        let number = samples[start][4];
        let mut end = start + 1;
        while end < samples.len() && samples[end][4] == number && vsync(&samples[end]) - vsync(&samples[end - 1]) < 60 {
            end += 1;
        }
        let early = start > 0 && samples[start - 1][5] == number && vsync(&samples[start - 1]) + 1 == vsync(&samples[start]);
        let run = &samples[if early { start - 1 } else { start }..end];
        start = end;
        let step = closing_step(closing);
        if CLOSING_RAISED.contains(&number) {
            closing += 1;
        }
        if number != want {
            continue;
        }
        let gapless = run.windows(2).position(|w| vsync(&w[1]) != vsync(&w[0]) + 1).map_or(run.len(), |i| i + 1);
        let mut shot = Shot::new(&shots, number, mirror);
        shot.raise(step);
        println!("run from vsync {} len {gapless} step {step}", vsync(&run[0]));
        for (k, s) in run[..gapless].iter().enumerate() {
            let fr = |i: u8| mat(s, B995_TAB + i as usize * 0x40);
            shot.step(fr);
            let v = shot.view();
            let b = shot.basis(&fr);
            let g = [f(s, B995_CAM), f(s, B995_CAM + 4), f(s, B995_CAM + 8)];
            let gl = [f(s, B995_CAM + 16), f(s, B995_CAM + 20), f(s, B995_CAM + 24)];
            let rel = |e: [f32; 3]| -> [f32; 3] {
                let d = [e[0] - b[3][0], e[1] - b[3][1], e[2] - b[3][2]];
                std::array::from_fn(|r| (0..3).map(|i| d[i] * b[r][i]).sum())
            };
            let (ge, oe) = (rel(g), rel(v.eye));
            if std::env::var("HST_PITCH").is_ok() {
                let p = |e: [f32; 3]| (-e[1] / (e[0] * e[0] + e[1] * e[1] + e[2] * e[2]).sqrt()).asin().to_degrees();
                println!("P {k} {:.3} {:.3}", p(ge), p(oe));
                continue;
            }
            if k % 8 == 0 || k + 1 == gapless {
                let dist = (0..3).map(|i| (ge[i] - oe[i]).powi(2)).sum::<f32>().sqrt();
                println!(
                    "  {k:3} game {:6.2} {:6.2} {:6.2}  ours {:6.2} {:6.2} {:6.2}  off {dist:5.2}  look game {:5.2} {:5.2} {:5.2} ours {:5.2} {:5.2} {:5.2}",
                    ge[0], ge[1], ge[2], oe[0], oe[1], oe[2], gl[0], gl[1], gl[2], v.rot[2][0], v.rot[2][1], v.rot[2][2]
                );
            }
        }
    }
}

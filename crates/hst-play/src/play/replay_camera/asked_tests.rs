//! B1057: the replays a button asked for (□), through the app's frame loop. Needs the ISO.
//!
//! The original (PCSX2 slot 4, □ in each point's post-point, 11 replays: context/b1029/orig_ask4.txt; journal
//! research/journal/2026-12-09-b1057-asked-replays): an asked replay is drawn from the serve set-up and opens on the
//! serve shot, the serve list's next in turn (one list for both servers). That holds to 7..20 ticks after the serve.
//! A point the serve ended then cuts straight to the closing shot; a rally goes to tracking shot 0x6, then the close-up
//! of a winning shot, then the closing shot. A replay that has not been started over always tracks on 0x6.

use super::super::*;
use super::ReplayCamera;
use super::hold_tests::app_of;

/// One asked replay as drawn: the point's shots, and each shot shown in turn with its frames.
struct Asked {
    shots: Vec<super::Rec>,
    shown: Vec<(u8, u32)>,
}

/// The replays □ asks for in each post-point of `frames` frames of a bot match of `chars` (the game's own never chosen).
fn asked(chars: Vec<usize>, frames: usize) -> Vec<Asked> {
    let mut app = app_of(chars);
    let (mut out, mut was, mut whole) = (Vec::<Asked>::new(), false, 0);
    for _ in 0..frames {
        app.update();
        let w = app.world_mut();
        let mut g = w.resource_mut::<Game>();
        g.instant.decision.replay = false;
        let ask = !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown != 0 && g.instant.point_asked == 0;
        if ask {
            w.resource_mut::<Pads>().slots[0].serve = true;
        }
        let g = w.resource::<Game>();
        let (replaying, over) = (g.instant.replaying, g.score.match_over && g.phase != Phase::Post);
        let rc = w.resource::<ReplayCamera>();
        if replaying && !was {
            out.push(Asked { shots: rc.live.clone(), shown: vec![] });
        }
        if replaying && let Some(d) = out.last_mut() {
            let n = rc.shot.as_ref().map_or(0, |s| s.number);
            match d.shown.last_mut() {
                Some((m, f)) if *m == n => *f += 1,
                _ => d.shown.push((n, 1)),
            }
        }
        if !replaying && was {
            whole = out.len();
        }
        was = replaying;
        if over && !replaying {
            break;
        }
    }
    out.truncate(whole);
    out
}

/// B1057: an asked replay opens on the serve shot (the serve list in turn, replay after replay) and holds it at least
/// half a second; a point the serve ended then closes at once, a rally tracks on 0x6 (and shows a winning shot's
/// close-up) before the close; every asked replay ends on a closing shot from the end lists.
#[test]
fn asked_replay_opens_on_serve_then_closes() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut seen = [0; 3];
    for chars in [vec![6, 1], vec![3, 6]] {
        let replays = asked(chars.clone(), 60 * 60 * 3);
        let serve_list = {
            let app = app_of(chars.clone());
            app.world().resource::<ReplayCamera>().picks.lists.by_type[0].clone()
        };
        let serve_list: Vec<u8> = serve_list.iter().copied().filter(|&n| n != 0).collect();
        for (i, d) in replays.iter().enumerate() {
            let won = d.shots.len() >= 2 && d.shots.last().is_some_and(|s| matches!(s.kind, 3 | 6));
            eprintln!("{chars:?} asked {}: shots {} won {won} shown {:x?}", i + 1, d.shots.len(), d.shown);
            // the frames the instant skip runs in show the shot at the first drawn tick; the post-point cut-away
            // takes the camera (no shot) once the closing shot is over
            let shown = match d.shown.split_last() {
                Some((&(0, _), rest)) if !rest.is_empty() => rest,
                _ => &d.shown[..],
            };
            let (&(first, held), rest) = shown.split_first().expect("nothing shown");
            assert_eq!(first, serve_list[i % serve_list.len()], "{chars:?} asked {}: not opened on the serve list's next: {:x?}", i + 1, d.shown);
            assert!(held >= 30, "{chars:?} asked {}: serve shot on {held} frames: {:x?}", i + 1, d.shown);
            let (&(last, _), between) = rest.split_last().expect("no closing shot");
            assert!(
                (0x53..=0x5a).contains(&last) && last != hst_sim::cutaway::STILL,
                "{chars:?} asked {}: ends on {last:#x}, not a closing shot: {:x?}",
                i + 1,
                d.shown
            );
            if d.shots.len() == 1 {
                assert!(between.is_empty(), "{chars:?} asked {}: the serve ended the point, yet {:x?}", i + 1, d.shown);
                seen[0] += 1;
                continue;
            }
            assert_eq!(between.first().map(|s| s.0), Some(6), "{chars:?} asked {}: rally not tracked on 0x6: {:x?}", i + 1, d.shown);
            for &(n, f) in between {
                assert!(f >= 30, "{chars:?} asked {}: shot {n:#x} on screen {f} frames: {:x?}", i + 1, d.shown);
            }
            if won {
                let close = between.iter().rev().find(|s| s.0 != hst_sim::cutaway::STILL).map(|s| s.0);
                assert!(close.is_some_and(|n| (0x26..=0x50).contains(&n)), "{chars:?} asked {}: no close-up of the winning shot: {:x?}", i + 1, d.shown);
                seen[1] += 1;
            } else {
                seen[2] += 1;
            }
        }
    }
    eprintln!("ended by the serve, won by the last shot, lost: {seen:?}");
    assert!(seen[1] > 0 && seen[0] + seen[2] > 0, "a kind of asked replay not seen: {seen:?}");
}

/// B1057: the game's own replay of a point with no marked shot leaves the serve list's counter alone (its fast-forward
/// shows no serve) and moves the first-shot list on; one with a marked shot moves only the serve list on by one, as the original's did over 27 forced replays on
/// slot 5 (context/b1016/log.txt: 0x1d, 0x21, 0x1e, unmarked, 0x22, ... unmarked, 0x22). Bot matches, the game's own
/// replay forced at every point.
#[test]
fn unmarked_replay_leaves_the_serve_list() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut seen = [0; 2];
    for chars in [vec![6, 1], vec![3, 6]] {
        let mut app = app_of(chars.clone());
        let (mut was, mut before, mut start, mut half) = (false, (0, 0), (0, 0), false);
        for _ in 0..60 * 60 * 3 {
            app.update();
            let w = app.world_mut();
            let mut g = w.resource_mut::<Game>();
            if !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
                g.instant.decision.replay = true;
            }
            let replaying = g.instant.replaying;
            let over = g.score.match_over && g.phase != Phase::Post;
            let picks = &w.resource::<ReplayCamera>().picks;
            let serve = (picks.by_type[0], picks.serve);
            // the instant skip runs in the frame the replay starts: the counter as the last frame before it left it
            if replaying && !was {
                start = before;
            }
            if !replaying {
                before = serve;
            }
            if replaying {
                half = w.resource::<replay_pace::Pace>().half_speed();
            }
            if !replaying && was {
                let before = start;
                // (serve list, first-shot list): an unmarked replay moves only the first-shot list, a marked one
                // only the serve list (the original's first-shot list moved once over 24 marked replays: 0x5f, 0x5d)
                let want = if half { (before.0, before.1 + 1) } else { (before.0 + 1, before.1) };
                eprintln!("{chars:?} unmarked {half}: counters {before:?} -> {serve:?}");
                assert_eq!(serve, want, "{chars:?}: unmarked {half}, counters (serve, first shot) {before:?} -> {serve:?}");
                seen[half as usize] += 1;
            }
            was = replaying;
            if over && !replaying {
                break;
            }
        }
    }
    eprintln!("marked, unmarked: {seen:?}");
    assert!(seen.iter().all(|&n| n > 0), "a kind of replay not seen: {seen:?}");
}

/// B1057: △ (Change Camera) during a replay starts it over on the next tracking pair, and the replays after it keep
/// that pair, as the original's did (slot 4: □ on each point, △ once in the first replay's rally: that replay and every
/// later one tracked on 0x15, not 0x6; context/b1057/tri1). Bot match through the app's frame loop.
#[test]
fn changed_camera_carries_to_later_replays() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut app = app_of(vec![6, 1]);
    let pair = app.world().resource::<ReplayCamera>().picks.lists.tracking[1];
    let want = if pair[1] == 0 { pair[0] } else { pair[1] };
    let (mut pressed, mut later, mut tracked) = (false, 0, vec![]);
    for _ in 0..60 * 60 * 3 {
        app.update();
        let w = app.world_mut();
        let mut g = w.resource_mut::<Game>();
        g.instant.decision.replay = false;
        let ask = !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown != 0 && g.instant.point_asked == 0;
        let g = w.resource::<Game>();
        let triangle = !pressed && g.instant.replaying && g.phase == Phase::Rally && g.shots >= 1 && instant_replay::restartable(g, false);
        let replays = g.instant.replays;
        let shot = w.resource::<ReplayCamera>().shot.as_ref().map(|s| s.number);
        if ask {
            w.resource_mut::<Pads>().slots[0].serve = true;
        }
        if triangle {
            w.resource_mut::<Pads>().slots[0].shot = Some(hst_sim::shot::kind::LOB);
            pressed = true;
        }
        // the replays after the started-over one: their tracking shots (0x6..0x15 bar the close-ups)
        if pressed && replays >= 3 && let Some(n) = shot.filter(|n| (6..=0x15).contains(n)) {
            later = replays;
            if tracked.last() != Some(&(replays, n)) {
                tracked.push((replays, n));
            }
        }
        if later >= 5 {
            break;
        }
    }
    eprintln!("tracking after △: {tracked:x?}, want {want:#x}");
    assert!(pressed && !tracked.is_empty(), "no replay after the △: {tracked:x?}");
    assert!(tracked.iter().all(|&(_, n)| n == want), "later replays not on the changed pair's {want:#x}: {tracked:x?}");
}

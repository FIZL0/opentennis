//! B850b: the match debug report: every match a player plays leaves one text file in the data folder's
//! `match-debug/`, named by when it started (UTC) and never overwritten, the newest [`KEEP`] kept. It says what was
//! played (mode, line-up, court, umpire, mods), how it ended (finished, quit or the game closed, and when), the
//! graphics settings, GPU and driver, the installed mods, and, back at the menu, the menu hand's state as the menus
//! report it ([`menu_hand`]). Written as it goes (the start at once), so a crash still leaves the first part.
//! Unattended `--shot` runs, bug-recording replays and windowless runs (tests) write none.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::play::Game;
use crate::play::save_game::Setup;

/// How many reports `match-debug/` keeps.
const KEEP: usize = 50;
/// Frames the menu runs after a match before its hand is looked at (its first frames load and pose it).
const MENU_SETTLE: u32 = 60;

/// The report being written: its file, when its match started, and whether the match has ended (then it waits for
/// the menu, `frames` counting the menu's frames).
struct Report {
    path: PathBuf,
    at: web_time::Instant,
    ended: Option<web_time::Instant>,
    frames: u32,
}

static REPORT: Mutex<Option<Report>> = Mutex::new(None);
static MENU_HAND: OnceLock<fn(&mut World) -> String> = OnceLock::new();

/// The menus' account of their pointing hand (assets loaded, pose), for the report's last part: the front-end
/// registers it when it builds the hand.
pub fn menu_hand(f: fn(&mut World) -> String) {
    let _ = MENU_HAND.set(f);
}

/// The data folder's report folder.
pub fn dir() -> PathBuf {
    crate::disc::data_dir().join("match-debug")
}

/// Whether this run writes reports: a player's run with a window, not a `--shot` run or a bug recording's replay.
fn wanted(w: &mut World) -> bool {
    !cfg!(target_arch = "wasm32")
        && w.get_resource::<crate::Args>().is_some_and(|a| a.shot.is_none())
        && std::env::var_os("HST_REPLAY").is_none()
        && w.query_filtered::<(), With<PrimaryWindow>>().iter(w).next().is_some()
}

fn append(path: &Path, text: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(path) {
        let _ = f.write_all(text.as_bytes());
    }
}

/// Every frame (after the exit checks): opens a report when a match comes up, notes a quit of the whole game, and
/// once the menu after a match has settled, adds the menu hand and closes the report.
pub fn watch(w: &mut World) {
    if REPORT.lock().unwrap().is_none() && !w.contains_resource::<Game>() {
        return;
    }
    if !wanted(w) {
        return;
    }
    let game = w.contains_resource::<Game>();
    let menu = crate::mode::running(w) && !game;
    let mut slot = REPORT.lock().unwrap();
    match slot.as_mut() {
        // the last match's report still waiting for a menu, but this is the next match: it went straight on
        Some(r) if game && r.ended.is_some() => {
            append(&r.path, "\n== Next ==\nAnother match started straight away (no menu in between).\n");
            *slot = None;
        }
        Some(r) if menu && r.ended.is_some() => {
            r.frames += 1;
            if r.frames >= MENU_SETTLE {
                let ended = r.ended.expect("checked").elapsed().as_secs_f32();
                let path = r.path.clone();
                *slot = None;
                drop(slot);
                let hand = MENU_HAND.get().map_or_else(|| "not reported (this menu has no hand)".to_string(), |f| f(w));
                append(&path, &format!("\n== Back at the menu ==\nAt: {} UTC ({ended:.1} s after the match ended)\nMenu hand:\n{hand}\n", crate::utc_stamp::now()));
                return;
            }
        }
        _ => {}
    }
    if slot.is_none() && game {
        drop(slot);
        open(w);
        slot = REPORT.lock().unwrap();
    }
    // the game closing (its window, a real quit) with the match on
    if slot.as_ref().is_some_and(|r| r.ended.is_none()) && w.get_resource::<Messages<AppExit>>().is_some_and(|m| !m.is_empty()) {
        drop(slot);
        end(w, "the game was closed during the match");
    }
}

/// The match is going away (`mode::teardown`, before its resources go): its ending into the report.
pub fn left(w: &mut World) {
    if w.contains_resource::<Game>() && REPORT.lock().unwrap().as_ref().is_some_and(|r| r.ended.is_none()) {
        let how = if w.resource::<Game>().score.match_over { "finished (the match was played out)" } else { "quit before the end" };
        end(w, how);
    }
}

fn end(w: &mut World, how: &str) {
    let mut slot = REPORT.lock().unwrap();
    let Some(r) = slot.as_mut() else { return };
    let mut s = format!("\n== Ended ==\nHow: {how}\nAt: {} UTC ({} into the match)\n", crate::utc_stamp::now(), clock(r.at.elapsed().as_secs()));
    if let Some(g) = w.get_resource::<Game>() {
        let sc = &g.score;
        let _ = writeln!(s, "Score: sets {}-{}, games {}-{}, points {}-{}{}", sc.sets[0], sc.sets[1], sc.games[0], sc.games[1], sc.points[0], sc.points[1], if sc.tiebreak { " (tiebreak)" } else { "" });
        let _ = writeln!(s, "Score in full: {sc:?}");
    }
    append(&r.path, &s);
    r.ended = Some(web_time::Instant::now());
}

fn clock(secs: u64) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// A new report for the match now in `w`: what it is and what it runs on.
fn open(w: &mut World) {
    let dir = dir();
    let _ = std::fs::create_dir_all(&dir);
    let stamp = crate::utc_stamp::now();
    let mut path = dir.join(format!("{stamp}.txt"));
    // two matches in one second (a quick quit and restart): the second gets its own file
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{stamp}-{n}.txt"));
        n += 1;
    }
    append(&path, &header(w, &stamp));
    prune(&dir, KEEP);
    *REPORT.lock().unwrap() = Some(Report { path, at: web_time::Instant::now(), ended: None, frames: 0 });
}

/// The report's first part.
pub fn header(w: &mut World, stamp: &str) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "OpenTennis {} (build {}): match debug report", env!("CARGO_PKG_VERSION"), option_env!("HST_BUILD").unwrap_or("?"));
    let _ = writeln!(s, "Started: {stamp} UTC");
    let online = w.contains_resource::<crate::play::netplay::Netplay>();
    match Setup::of(w, Vec::new()) {
        Some(st) => {
            let _ = writeln!(
                s,
                "Mode: {}, {}, {} set(s) of {} games, rules of release {} at {} Hz",
                if online { "online" } else { "local" },
                if st.singles { "singles" } else { "doubles" },
                st.sets,
                st.games,
                st.rules,
                st.hz
            );
            s.push_str("\n== Players ==\n");
            for (i, c) in st.chars.iter().enumerate() {
                let seat = if st.humans.get(i).copied().unwrap_or(false) { "person" } else { "computer" };
                let m = st.mods.get(i).and_then(|m| m.as_ref()).map_or_else(String::new, |m| format!(", mod {} {}", m.folder, m.version));
                let _ = writeln!(
                    s,
                    "Player {}: character {c}, costume {}, {seat}, hands swapped {}, handicap {}{m}",
                    i + 1,
                    st.outfits.get(i).copied().unwrap_or(0),
                    st.swap_hands.get(i).copied().unwrap_or(false),
                    st.handicaps.get(i).copied().unwrap_or(0)
                );
            }
            let pin = |m: &Option<crate::play::save_game::ModPin>| m.as_ref().map_or_else(String::new, |m| format!(", mod {} {}", m.folder, m.version));
            let _ = writeln!(s, "Court: {}{}{}", st.court, st.stage.map_or_else(String::new, |n| format!(" (stage {n})")), pin(&st.court_mod));
            let _ = writeln!(s, "Umpire: {}{}", st.umpire, pin(&st.umpire_mod));
            let _ = writeln!(s, "Setup in full: {st:?}");
        }
        None => s.push_str("Mode: unknown (the match had no line-up yet)\n"),
    }
    s.push_str("\n== Graphics ==\n");
    match w.get_resource::<crate::graphics::Graphics>() {
        Some(g) => _ = writeln!(s, "Settings: {g:?}"),
        None => s.push_str("Settings: not loaded\n"),
    }
    match w.get_resource::<bevy::render::renderer::RenderAdapterInfo>() {
        Some(a) => _ = writeln!(s, "GPU: {} ({:?}, {:?}), driver {} {}", a.name, a.device_type, a.backend, a.driver, a.driver_info),
        None => s.push_str("GPU: unknown (no renderer)\n"),
    }
    if let Some(win) = w.query_filtered::<&Window, With<PrimaryWindow>>().iter(w).next() {
        let r = &win.resolution;
        let _ = writeln!(s, "Window: {}x{} px, scale {}, {:?}, {:?}", r.physical_width(), r.physical_height(), r.scale_factor(), win.mode, win.present_mode);
    }
    let _ = writeln!(s, "System: {} {}", std::env::consts::OS, std::env::consts::ARCH);
    s.push_str("\n== Installed mods ==\n");
    let mods = installed_mods();
    if mods.is_empty() {
        s.push_str("none\n");
    }
    for m in mods {
        let _ = writeln!(s, "{m}");
    }
    s
}

/// Every installed mod as `folder version`, sorted.
fn installed_mods() -> Vec<String> {
    if cfg!(target_arch = "wasm32") {
        return Vec::new();
    }
    crate::mods::dirs(crate::modfs::root())
        .iter()
        .map(|d| format!("{} {}", d.file_name().map_or_else(|| d.display().to_string(), |n| n.to_string_lossy().into_owned()), crate::modstore::version(d)))
        .collect()
}

/// The newest `keep` reports by name (they start with their UTC time), the rest deleted.
fn prune(dir: &Path, keep: usize) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut names: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "txt")).collect();
    names.sort();
    let extra = names.len().saturating_sub(keep);
    for p in &names[..extra] {
        let _ = std::fs::remove_file(p);
    }
}

#[cfg(test)]
#[path = "debug_report_tests.rs"]
mod tests;

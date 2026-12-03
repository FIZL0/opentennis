//! B890: each match's setup in the recording, so `HST_REPLAY=FILE --match N` can start that match directly and play
//! only its inputs, whatever menus, names or mods the developer's machine has.
//!
//! The menus hand a match over as its command-line flags (characters and outfits, court, rules, sides, which pads
//! play, names, the computer players' rows, the mods by folder): those go in the frame after the match was asked for
//! ([`Frame::m`]), with each mod's id and version and the front end's dice and clock as they stood. The match's seed
//! (the shared generator's seed and `rand()`'s state, which the match setup draws everything else from) goes in the
//! frame after the setup took it ([`Frame::ms`]).
//!
//! A replay of one match takes the frames from its setup to the next loading screen after it (the way back to the
//! menus or into the next match), with the pads, keys and window as they stood put on its first frame, and each mod
//! found by id and version among this machine's mods, else fetched from the mod store at that version.

use super::file::{Frame, PadEvent};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// A match as the menus started it.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct MatchStart {
    /// The flags the match was started with (as on the command line, without the disc).
    pub flags: Vec<String>,
    /// The mods the flags name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<MatchMod>,
    /// The front end's dice drawn so far and the session clock (nanoseconds), so the match's loading hint and the
    /// like draw as they did.
    #[serde(default)]
    pub draws: u64,
    #[serde(default)]
    pub live: u64,
}

/// A mod a match's flags name.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct MatchMod {
    /// Which flag value names it (a folder, or an id for `--court-mod-id` / `--umpire-mod-id`).
    pub at: usize,
    pub id: String,
    pub version: String,
    /// Its folder's name on the player's machine.
    pub dir: String,
}

/// The match's seed: the shared generator's seed and `rand()`'s state as the setup took them.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MatchSeed {
    pub rand: hst_sim::rng::Rand,
    pub shared: u32,
}

impl From<&hst_sim::rng::Seed> for MatchSeed {
    fn from(s: &hst_sim::rng::Seed) -> Self {
        MatchSeed { rand: s.rand, shared: s.shared }
    }
}

impl From<&MatchSeed> for hst_sim::rng::Seed {
    fn from(s: &MatchSeed) -> Self {
        hst_sim::rng::Seed { rand: s.rand, shared: s.shared }
    }
}

/// The flags whose next value is a mod's folder, and those whose next value is a mod's id.
const DIR_FLAGS: [&str; 3] = ["--mod", "--court-mod", "--umpire-mod"];
const ID_FLAGS: [&str; 2] = ["--court-mod-id", "--umpire-mod-id"];

/// Where in `flags` mods are named: (the value's place, whether it's an id).
fn mod_values(flags: &[String]) -> Vec<(usize, bool)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < flags.len() {
        let f = flags[i].as_str();
        if f == "--slot-mod" {
            if i + 2 < flags.len() {
                out.push((i + 2, false));
            }
            i += 3;
        } else if DIR_FLAGS.contains(&f) || ID_FLAGS.contains(&f) {
            if i + 1 < flags.len() {
                out.push((i + 1, ID_FLAGS.contains(&f)));
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    out
}

/// A mod folder's id (its `mod.json`'s, else the folder's name) and version.
pub fn identity(dir: &Path) -> (String, String) {
    let j: serde_json::Value = crate::modfs::read(&dir.join("mod.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let id = j["id"].as_str().map(str::to_string).unwrap_or_else(|| dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    (id, crate::modstore::version(dir))
}

fn folder_name(dir: &Path) -> String {
    dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// The mod with id `id` installed under `root` (any version).
fn by_id(root: &Path, id: &str) -> Option<PathBuf> {
    crate::mods::dirs(root).into_iter().find(|d| identity(d).0 == id)
}

/// Versions `a` and `b` are the same ("1.0" is "1", no version is "1").
pub fn same_version(a: &str, b: &str) -> bool {
    !crate::modstore::newer(a, b) && !crate::modstore::newer(b, a)
}

impl MatchStart {
    /// The match `flags` start, its mods read from their folders (an id flag's from `mods_root`).
    pub fn of(flags: &[String], mods_root: &Path, draws: u64, live: u64) -> MatchStart {
        let mods = mod_values(flags)
            .into_iter()
            .filter_map(|(at, id_flag)| {
                let dir = if id_flag { by_id(mods_root, &flags[at])? } else { PathBuf::from(&flags[at]) };
                let (id, version) = identity(&dir);
                Some(MatchMod { at, id, version, dir: folder_name(&dir) })
            })
            .collect();
        MatchStart { flags: flags.to_vec(), mods, draws, live }
    }

    /// The flags with each mod pointed at this machine's copy at the recorded version: one under `here` with the same
    /// id and version, else what `fetch` brings (the mod store's), else why not.
    pub fn resolve(&self, here: &Path, fetch: &mut dyn FnMut(&MatchMod) -> Result<PathBuf, String>) -> Result<Vec<String>, String> {
        let mut flags = self.flags.clone();
        for m in &self.mods {
            if m.at >= flags.len() || m.at == 0 {
                return Err(format!("the match's flags don't name mod {}", m.id));
            }
            let local = crate::mods::dirs(here).into_iter().find(|d| {
                let (id, v) = identity(d);
                id == m.id && same_version(&v, &m.version)
            });
            let dir = match local {
                Some(d) => d,
                None => fetch(m).map_err(|why| format!("mod {} ({}) version {}: {why}", m.id, m.dir, m.version))?,
            };
            flags[m.at] = dir.to_string_lossy().into_owned();
            // an id flag: the folder found instead
            if let Some(f) = ID_FLAGS.iter().find(|f| flags[m.at - 1] == **f) {
                flags[m.at - 1] = f.trim_end_matches("-id").to_string();
            }
        }
        Ok(flags)
    }
}

/// The places of the frames that start a match, in order.
pub fn starts(frames: &[Frame]) -> Vec<usize> {
    frames.iter().enumerate().filter(|(_, f)| f.m.is_some()).map(|(i, _)| i).collect()
}

/// The match starting at frame `at`: its setup, its seed (if the recording got that far) and its frames, from the
/// setup to the next loading screen after the match's own (or the next match, or the end), the first frame carrying
/// the pads, keys and window size as they stood.
pub fn cut(frames: &[Frame], at: usize) -> Option<(MatchStart, Option<MatchSeed>, Vec<Frame>)> {
    let start = (**frames.get(at)?.m.as_ref()?).clone();
    let (mut covered, mut out_again, mut end) = (false, false, frames.len());
    for (i, f) in frames.iter().enumerate().skip(at) {
        if i > at && f.m.is_some() || out_again && f.c {
            end = i;
            break;
        }
        covered |= f.c;
        out_again |= covered && !f.c;
    }
    let mut cut = frames[at..end].to_vec();
    let seed = cut.iter().find_map(|f| f.ms.clone());
    let before = &frames[..at];
    let first = &mut cut[0];
    let mut pads = standing_pads(before);
    pads.append(&mut first.p);
    first.p = pads;
    if first.k.is_none() {
        first.k = before.iter().rev().find_map(|f| f.k.clone()).filter(|k| !k.is_empty());
    }
    if first.w.is_none() {
        first.w = before.iter().rev().find_map(|f| f.w);
    }
    Some((start, seed, cut))
}

/// The pads connected after `frames`, as events that connect them again and set their buttons and sticks as they
/// stood (only those off rest).
fn standing_pads(frames: &[Frame]) -> Vec<PadEvent> {
    let mut on: Vec<(u8, PadEvent)> = Vec::new();
    let mut state: Vec<(u8, PadEvent)> = Vec::new();
    for e in frames.iter().flat_map(|f| &f.p) {
        let pad = e.pad();
        match e {
            PadEvent::On { .. } => {
                on.retain(|(p, _)| *p != pad);
                state.retain(|(p, _)| *p != pad);
                on.push((pad, e.clone()));
            }
            PadEvent::Off { .. } => {
                on.retain(|(p, _)| *p != pad);
                state.retain(|(p, _)| *p != pad);
            }
            PadEvent::B { b, .. } => {
                state.retain(|(p, s)| !(*p == pad && matches!(s, PadEvent::B { b: x, .. } if x == b)));
                state.push((pad, e.clone()));
            }
            PadEvent::A { a, .. } => {
                state.retain(|(p, s)| !(*p == pad && matches!(s, PadEvent::A { a: x, .. } if x == a)));
                state.push((pad, e.clone()));
            }
        }
    }
    let held = |e: &PadEvent| matches!(e, PadEvent::B { v, .. } | PadEvent::A { v, .. } if *v != 0.0);
    // (connected in the order they were: the replay makes its pads in that order, as the recording's ids count them)
    on.sort_by_key(|(p, _)| *p);
    let mut out: Vec<PadEvent> = on.iter().map(|(_, e)| e.clone()).collect();
    out.extend(state.into_iter().filter(|(p, e)| on.iter().any(|(q, _)| q == p) && held(e)).map(|(_, e)| e));
    out
}

/// The mod store's copy of `m` at its recorded version, installed under `root` (waits up to two minutes).
#[cfg(not(target_arch = "wasm32"))]
pub fn from_store(m: &MatchMod, root: &Path) -> Result<PathBuf, String> {
    use crate::modstore::{self, Event};
    let wait = |what: &str, mut got: Box<dyn FnMut(Event) -> Option<Result<(), String>>>| -> Result<(), String> {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while std::time::Instant::now() < until {
            for e in modstore::take() {
                if let Some(r) = got(e) {
                    return r;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        Err(format!("the mod store didn't answer ({what})"))
    };
    let listing = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    modstore::list(true);
    let l = listing.clone();
    wait(
        "listing",
        Box::new(move |e| match e {
            Event::Listing(r) => Some(r.map(|v| *l.lock().unwrap() = v)),
            _ => None,
        }),
    )?;
    let e = listing.lock().unwrap().iter().find(|e| e.meta.id == m.id && same_version(&e.meta.version, &m.version)).cloned();
    let Some(e) = e else { return Err("not installed here at that version, and the mod store doesn't have it".into()) };
    std::fs::create_dir_all(root).map_err(|e| format!("{}: {e}", root.display()))?;
    eprintln!("HST_REPLAY: fetching mod {} version {} from the mod store", m.id, m.version);
    modstore::install(&e, root, false);
    let key = e.key();
    wait(
        "download",
        Box::new(move |e| match e {
            Event::Installed(k, r) if k == key => Some(r.map(|_| ())),
            _ => None,
        }),
    )?;
    by_id(root, &m.id).ok_or_else(|| "the mod store's copy didn't install".into())
}

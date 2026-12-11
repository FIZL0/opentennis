//! A bug recording on disk: a `HSTREC 1` line, then chunks (a little-endian u32 length and that many bytes of
//! deflate), which inflate to text lines: the first chunk the [`Header`] as one JSON line, the rest one JSON line a frame
//! ([`Frame`]). Chunks are appended as the session runs, so a recording cut short by a crash still reads.

use bevy::input::gamepad::{GamepadAxis, GamepadButton};
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const FORMAT: u32 = 1;
pub const EXT: &str = "hstrec";
const MAGIC: &[u8] = b"HSTREC 1\n";

/// The data folder's files a replay needs (settings, saves, progress, picks…): small text and save files only, never
/// the store token, logs or caches.
const SNAPSHOT_MAX: u64 = 256 * 1024;
const SNAPSHOT_TOTAL: usize = 2 * 1024 * 1024;

/// What the session started with.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Header {
    pub format: u32,
    /// The game's version and commit.
    pub build: String,
    pub os: String,
    pub seed: u64,
    /// The clock at launch, microseconds since 1970.
    pub unix_micros: i64,
    /// Seconds east of UTC.
    pub utc_offset: i32,
    pub args: Vec<String>,
    /// settings.txt as it was.
    pub settings: String,
    pub mods: Vec<ModLine>,
    /// The data folder's small files (path relative to it, bytes).
    pub files: Vec<(String, Vec<u8>)>,
}

/// One installed mod.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct ModLine {
    pub dir: String,
    pub kind: String,
    pub version: String,
}

/// One frame.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Frame {
    /// Its length, nanoseconds.
    pub d: u64,
    /// A loading screen was up as it started.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub c: bool,
    /// The keys held, when they changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub k: Option<Vec<KeyCode>>,
    /// The keys pressed and released this frame.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub jp: Vec<KeyCode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub jr: Vec<KeyCode>,
    /// The keyboard's events (the text typed into names and searches).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub t: Vec<Typed>,
    /// The controllers' events.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub p: Vec<PadEvent>,
    /// The window's new size: physical width, height, scale factor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w: Option<[f32; 3]>,
    /// On the first frame after a loading screen: the fixed (match) clock's time past its last tick, nanoseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub o: Option<u64>,
    /// B890: a match was started (the frame after the menus asked for it): its setup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub m: Option<Box<super::match_start::MatchStart>>,
    /// B890: the match's setup took its seed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ms: Option<super::match_start::MatchSeed>,
}

/// A keyboard event.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Typed {
    pub code: KeyCode,
    pub key: Key,
    pub down: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeat: bool,
}

impl From<&KeyboardInput> for Typed {
    fn from(k: &KeyboardInput) -> Self {
        Typed { code: k.key_code, key: k.logical_key.clone(), down: k.state.is_pressed(), text: k.text.as_ref().map(|t| t.to_string()), repeat: k.repeat }
    }
}

impl Typed {
    pub fn event(&self, window: bevy::prelude::Entity) -> KeyboardInput {
        use bevy::input::ButtonState;
        KeyboardInput {
            key_code: self.code,
            logical_key: self.key.clone(),
            state: if self.down { ButtonState::Pressed } else { ButtonState::Released },
            text: self.text.as_deref().map(Into::into),
            repeat: self.repeat,
            window,
        }
    }
}

/// A controller's event; `pad` counts the controllers in the order they connected.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "e")]
pub enum PadEvent {
    /// B1136: `exact`: the pad sets its own state (the phone's on-screen pad, no backend): its buttons and stick go in
    /// as recorded, not through the pad settings' dead zones.
    On {
        pad: u8,
        name: String,
        vendor: Option<u16>,
        product: Option<u16>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        exact: bool,
    },
    Off { pad: u8 },
    B { pad: u8, b: GamepadButton, v: f32 },
    A { pad: u8, a: GamepadAxis, v: f32 },
}

impl PadEvent {
    pub fn pad(&self) -> u8 {
        match self {
            PadEvent::On { pad, .. } | PadEvent::Off { pad } | PadEvent::B { pad, .. } | PadEvent::A { pad, .. } => *pad,
        }
    }
}

/// Keys in one fixed order (`ButtonInput`'s sets have none).
pub fn sort_keys(k: &mut [KeyCode]) {
    k.sort_by_cached_key(|k| format!("{k:?}"));
}

/// A frame's line.
pub fn line(f: &Frame) -> String {
    serde_json::to_string(f).unwrap_or_default()
}

fn chunk(text: &str) -> Vec<u8> {
    let z = miniz_oxide::deflate::compress_to_vec(text.as_bytes(), 6);
    let mut out = (z.len() as u32).to_le_bytes().to_vec();
    out.extend(z);
    out
}

/// A new recording at `path` with its header.
pub fn create(path: &Path, h: &Header) -> std::io::Result<()> {
    let mut f = std::fs::File::create(path)?;
    f.write_all(MAGIC)?;
    f.write_all(&chunk(&(serde_json::to_string(h)? + "\n")))
}

/// Frame lines onto the recording at `path`.
pub fn append(path: &Path, lines: &str) -> std::io::Result<()> {
    std::fs::OpenOptions::new().append(true).open(path)?.write_all(&chunk(lines))
}

/// A recording's header and frames (a chunk cut short at the end, a crash's, is dropped).
pub fn parse(bytes: &[u8]) -> Result<(Header, Vec<Frame>), String> {
    let mut rest = bytes.strip_prefix(MAGIC).ok_or("not a bug recording")?;
    let mut text = String::new();
    while rest.len() >= 4 {
        let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        let Some(z) = rest.get(4..4 + n) else { break };
        let Ok(t) = miniz_oxide::inflate::decompress_to_vec(z) else { break };
        text.push_str(&String::from_utf8_lossy(&t));
        rest = &rest[4 + n..];
    }
    let mut lines = text.lines();
    let header: Header = serde_json::from_str(lines.next().ok_or("empty recording")?).map_err(|e| format!("header: {e}"))?;
    let frames = lines.map(|l| serde_json::from_str(l).map_err(|e| format!("frame: {e}"))).collect::<Result<_, _>>()?;
    Ok((header, frames))
}

/// The recordings in `dir`, oldest first.
pub fn listed(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == EXT)).collect();
    // `<unix secs>-<pid>`: by the time first
    v.sort_by_key(|p| {
        let s = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
        (s.split('-').next().and_then(|n| n.parse::<u64>().ok()).unwrap_or(0), s)
    });
    v
}

/// Only the newest `n` recordings in `dir` stay.
pub fn keep_newest(dir: &Path, n: usize) {
    let v = listed(dir);
    for p in &v[..v.len().saturating_sub(n)] {
        let _ = std::fs::remove_file(p);
    }
}

/// The mods installed under `root` (packs of mods, folders without mod.json, looked into), with their versions.
pub fn mods(root: &Path) -> Vec<ModLine> {
    let mut v: Vec<ModLine> = crate::mods::dirs(root)
        .iter()
        .map(|d| {
            let kind = match crate::mods::Kind::of_dir(d) {
                crate::mods::Kind::Character => "character".to_string(),
                crate::mods::Kind::Court => "court".into(),
                crate::mods::Kind::Umpire => "umpire".into(),
                crate::mods::Kind::Textures => "textures".into(),
                crate::mods::Kind::Other(k) => k,
            };
            ModLine { dir: d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), kind, version: crate::modstore::version(d) }
        })
        .collect();
    v.sort_by(|a, b| a.dir.cmp(&b.dir));
    v
}

/// Whether the data folder's file `name` (relative) goes in the recording.
fn wanted(name: &str) -> bool {
    let top = !name.contains('/');
    let ext = name.rsplit('.').next().unwrap_or_default();
    let secret_or_noise = matches!(name, "hf-token.txt" | "mods-store.json" | "pipelines.json") || name.starts_with("hst-log") || name.starts_with("desync-");
    !secret_or_noise && (top && matches!(ext, "txt" | "json") || name.starts_with("saves/") && matches!(ext, "json" | "sav"))
}

/// The data folder's small files a replay needs: its top level's .txt/.json and saves/ (not the store token, the
/// logs or caches), each up to 256 kB, 2 MB in all.
pub fn snapshot(data: &Path) -> Vec<(String, Vec<u8>)> {
    let mut names: Vec<String> = Vec::new();
    for (sub, prefix) in [(data.to_path_buf(), ""), (data.join("saves"), "saves/")] {
        for e in std::fs::read_dir(sub).into_iter().flatten().flatten() {
            if e.metadata().is_ok_and(|m| m.is_file() && m.len() <= SNAPSHOT_MAX) {
                names.push(format!("{prefix}{}", e.file_name().to_string_lossy()));
            }
        }
    }
    names.retain(|n| wanted(n));
    names.sort();
    let mut total = 0;
    let mut out = Vec::new();
    for n in names {
        let Ok(b) = std::fs::read(data.join(&n)) else { continue };
        total += b.len();
        if total > SNAPSHOT_TOTAL {
            break;
        }
        out.push((n, b));
    }
    out
}

#[cfg(test)]
pub(super) fn wanted_for_test(name: &str) -> bool {
    wanted(name)
}

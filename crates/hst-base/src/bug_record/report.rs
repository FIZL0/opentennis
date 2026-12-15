//! A bug report (Settings → Save Bug Report): one zip in the data folder's `bug-reports/` with `about.txt` (the build,
//! the system, settings.txt and the mods with their versions as they are now) and the last few sessions' recordings
//! (`recordings/*.hstrec`), for a player to send in. `HST_REPLAY=REPORT.zip#N` plays its N-th newest recording.
//! B951: and the end of the log (`hst-log.txt`, and `hst-log-previous.txt` from the launch before), so trouble the
//! recordings can't show (the network's, iroh's relay) can be read from it.

use std::path::{Path, PathBuf};

/// The folder in the data folder the reports go in.
pub const DIR: &str = "bug-reports";

/// The logs a report carries, from the log folder: this launch's and the one before's.
const LOGS: [&str; 2] = ["hst-log.txt", "hst-log-previous.txt"];

/// The most of each log a report carries: its last lines up to this many bytes.
const LOG_TAIL: u64 = 512 * 1024;

/// Where the logs are, if not the data folder (set at launch: [`log_dir`]).
static LOG_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// B951: the folder the game's log is written to (`hst-log.txt`), for the reports to carry its end.
pub fn log_dir(dir: &Path) {
    let _ = LOG_DIR.set(dir.to_path_buf());
}

/// F146: the folder the log is in (the data folder `data` unless [`log_dir`] named another) and its log files that
/// are there (this launch's first), for Settings → Share Log to hand over whole.
pub fn log_files(data: &Path) -> (PathBuf, Vec<PathBuf>) {
    let dir = LOG_DIR.get().map_or(data, PathBuf::as_path).to_path_buf();
    let files = LOGS.iter().map(|n| dir.join(n)).filter(|p| p.is_file()).collect();
    (dir, files)
}

/// The last [`LOG_TAIL`] bytes of the log at `path`, from a line's start; None if there's none.
fn log_tail(path: &Path) -> Option<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    let cut = len > LOG_TAIL;
    f.seek(SeekFrom::Start(len.saturating_sub(LOG_TAIL))).ok()?;
    let mut b = Vec::new();
    f.read_to_end(&mut b).ok()?;
    if cut {
        // the first line's cut off: from the next one on
        let start = b.iter().position(|&c| c == b'\n').map_or(b.len(), |i| i + 1);
        b.drain(..start);
    }
    Some(b)
}

/// The player's home folder (`HOME`, or `USERPROFILE` on Windows), if it's one worth hiding (not `/` or empty).
fn home() -> Option<&'static [u8]> {
    static HOME: std::sync::OnceLock<Option<Vec<u8>>> = std::sync::OnceLock::new();
    HOME.get_or_init(|| {
        let h = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).ok()?;
        let h = h.trim_end_matches(['/', '\\']);
        (!h.is_empty()).then(|| h.as_bytes().to_vec())
    })
    .as_deref()
}

/// B1089: `text` with the player's home folder written as `~` (it names their user name), for the log and the log a
/// bug report carries (`logfile.rs` writes the desktop log through it).
pub fn home_as_tilde(text: &[u8]) -> std::borrow::Cow<'_, [u8]> {
    match home() {
        Some(h) => tilde(text, h),
        None => std::borrow::Cow::Borrowed(text),
    }
}

/// `text` with each `home` that's a whole folder name (not the start of a longer one, as `/home/al` is of
/// `/home/alice`) written as `~`.
pub(super) fn tilde<'a>(text: &'a [u8], home: &[u8]) -> std::borrow::Cow<'a, [u8]> {
    let whole = |at: usize| text.get(at).is_none_or(|&c| !(c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.')));
    let mut out: Option<Vec<u8>> = None;
    let (mut i, mut from) = (0, 0);
    while i + home.len() <= text.len() {
        if text[i..].starts_with(home) && whole(i + home.len()) {
            let o = out.get_or_insert_with(Vec::new);
            o.extend_from_slice(&text[from..i]);
            o.push(b'~');
            i += home.len();
            from = i;
        } else {
            i += 1;
        }
    }
    match out {
        Some(mut o) => {
            o.extend_from_slice(&text[from..]);
            std::borrow::Cow::Owned(o)
        }
        None => std::borrow::Cow::Borrowed(text),
    }
}

/// Writes a report from data folder `data`'s recordings (this session's written out first). Returns its path.
pub fn save(data: &Path, build: &str) -> Result<PathBuf, String> {
    super::flush();
    // (the wall clock: the session clock runs behind it by every loading screen)
    let secs = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let day = crate::net::daily::day_of(secs);
    let t = secs.rem_euclid(86_400);
    let stamp = format!("{day}-{:02}{:02}{:02}", t / 3600, t % 3600 / 60, t % 60);
    let mut about = format!("Hot Shots Tennis bug report\nbuild: {build}\nsystem: {} {}\nmade: {stamp} UTC\nsession seed: {:016x}\n", std::env::consts::OS, std::env::consts::ARCH, super::seed());
    about.push_str("\n[mods]\n");
    for m in super::file::mods(&data.join("mods")) {
        about.push_str(&format!("{} ({}) version {}\n", m.dir, m.kind, m.version));
    }
    about.push_str("\n[settings.txt]\n");
    about.push_str(&std::fs::read_to_string(data.join("settings.txt")).unwrap_or_default());
    let mut entries = vec![("about.txt".to_string(), about.into_bytes())];
    let logs = LOG_DIR.get().map_or(data, PathBuf::as_path);
    for name in LOGS {
        if let Some(b) = log_tail(&logs.join(name)) {
            // B1089: the player's home folder (their user name) as `~`
            entries.push((name.to_string(), home_as_tilde(&b).into_owned()));
        }
    }
    for p in super::file::listed(&data.join(super::DIR)) {
        if let Ok(b) = std::fs::read(&p) {
            entries.push((format!("recordings/{}", p.file_name().unwrap_or_default().to_string_lossy()), b));
        }
    }
    let dir = data.join(DIR);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    // (shown to the player and opened: a whole path)
    let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
    // B962: a fresh file each time, even for two saves in one second (one already there is kept)
    let bytes = zip(&entries);
    for n in 1u32.. {
        let path = dir.join(if n == 1 { format!("bug-report-{stamp}.zip") } else { format!("bug-report-{stamp}-{n}.zip") });
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut f) => {
                use std::io::Write;
                return f.write_all(&bytes).map(|()| path.clone()).map_err(|e| format!("{}: {e}", path.display()));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    unreachable!()
}

/// Whether `bytes` are a report (a zip).
pub fn is_report(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04")
}

/// A report's recordings, oldest first: (name, bytes).
pub fn recordings(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    Ok(unzip(bytes)?.into_iter().filter(|(n, _)| n.starts_with("recordings/")).collect())
}

fn crc32(b: &[u8]) -> u32 {
    let mut c = !0u32;
    for &x in b {
        c ^= u32::from(x);
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xedb8_8320 } else { c >> 1 };
        }
    }
    !c
}

/// A zip of `entries`, stored (the recordings are deflated already).
pub(super) fn zip(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut out, mut central) = (Vec::new(), Vec::new());
    let u16le = |v: &mut Vec<u8>, x: u16| v.extend(x.to_le_bytes());
    let u32le = |v: &mut Vec<u8>, x: u32| v.extend(x.to_le_bytes());
    for (name, data) in entries {
        let (crc, size, offset) = (crc32(data), data.len() as u32, out.len() as u32);
        // local header: version 2.0, no flags, stored, 1980-01-01 00:00
        u32le(&mut out, 0x0403_4b50);
        for x in [20, 0, 0, 0, 0x21] {
            u16le(&mut out, x);
        }
        for x in [crc, size, size] {
            u32le(&mut out, x);
        }
        u16le(&mut out, name.len() as u16);
        u16le(&mut out, 0);
        out.extend(name.as_bytes());
        out.extend(data);
        u32le(&mut central, 0x0201_4b50);
        for x in [20, 20, 0, 0, 0, 0x21] {
            u16le(&mut central, x);
        }
        for x in [crc, size, size] {
            u32le(&mut central, x);
        }
        for x in [name.len() as u16, 0, 0, 0, 0] {
            u16le(&mut central, x);
        }
        u32le(&mut central, 0);
        u32le(&mut central, offset);
        central.extend(name.as_bytes());
    }
    let (at, len) = (out.len() as u32, central.len() as u32);
    out.extend(central);
    u32le(&mut out, 0x0605_4b50);
    for x in [0, 0, entries.len() as u16, entries.len() as u16] {
        u16le(&mut out, x);
    }
    u32le(&mut out, len);
    u32le(&mut out, at);
    u16le(&mut out, 0);
    out
}

/// The stored entries of a zip [`zip`] wrote.
pub(super) fn unzip(mut b: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let u16at = |b: &[u8], i: usize| u16::from_le_bytes([b[i], b[i + 1]]) as usize;
    let u32at = |b: &[u8], i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as usize;
    let mut out = Vec::new();
    while b.len() >= 30 && b.starts_with(b"PK\x03\x04") {
        if u16at(b, 8) != 0 {
            return Err("a compressed zip entry (not a report this game wrote)".into());
        }
        let (size, n, extra) = (u32at(b, 18), u16at(b, 26), u16at(b, 28));
        let start = 30 + n + extra;
        let data = b.get(start..start + size).ok_or("zip cut short")?;
        out.push((String::from_utf8_lossy(&b[30..30 + n]).into_owned(), data.to_vec()));
        b = &b[start + size..];
    }
    Ok(out)
}

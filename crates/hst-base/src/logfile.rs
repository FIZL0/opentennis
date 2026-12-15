//! Desktop macOS and Linux: a launch nobody watches (from the Finder, Dock or an app menu, where stdout and stderr go
//! to /dev/null or the journal) logs into `hst-log.txt` beside settings.txt, the launch before's kept as
//! `hst-log-previous.txt` (reopening after a crash would otherwise overwrite the crash's log), with the frame-rate log
//! on: as the phones do (`android.rs`, `ios.rs`). A terminal, pipe or file on stderr keeps it.
//! Each launch's log is its own file in `logs/` too ([`launch_log`], B850b), so a `--shot` run never rotates a player's out;
//! the phones' too (B958), and a launch that played online keeps its log apart ([`keep_online`]).

#[cfg(not(any(target_os = "ios", target_os = "android")))]
use {
    bevy::log::{BoxedFmtLayer, tracing_subscriber},
    bevy::prelude::*,
    std::os::fd::AsRawFd,
};

/// stdout and stderr into `dir/hst-log.txt` when nobody reads them. Call before the app's threads start.
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub fn unwatched_to(dir: &std::path::Path) {
    // SAFETY: isatty/fstat on fd 2 and dup2 of a file this function opened, before any thread of ours writes
    unsafe {
        let mut st: libc::stat = std::mem::zeroed();
        let kind = if libc::fstat(2, &mut st) == 0 { st.st_mode & libc::S_IFMT } else { 0 };
        if libc::isatty(2) == 1 || kind == libc::S_IFIFO || kind == libc::S_IFREG {
            return;
        }
        let Some(f) = launch_log(dir) else { return };
        libc::dup2(f.as_raw_fd(), 1);
        libc::dup2(f.as_raw_fd(), 2);
    }
    // the frame-rate log (`main.rs` log_fps, log_assets; `graphics.rs` log_draws) every 5 s, slow frames and stalls
    crate::FPS_LOG.store(true, std::sync::atomic::Ordering::Relaxed);
    eprintln!("OpenTennis {} (build {})", env!("CARGO_PKG_VERSION"), option_env!("HST_BUILD").unwrap_or("?"));
}

/// `LogPlugin::fmt_layer`: the engine's log on stderr, coloured only on a terminal (the codes would litter the file).
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub fn layer(_: &mut App) -> Option<BoxedFmtLayer> {
    // SAFETY: isatty only reads fd 2's state
    let tty = unsafe { libc::isatty(2) } == 1;
    Some(Box::new(tracing_subscriber::fmt::Layer::default().with_ansi(tty).with_writer(|| HomeAsTilde(std::io::stderr()))))
}

/// B1089: a writer that shows the home folder as `~` in what goes through it (the engine's log writes each line in one
/// go, so a path is never split between two writes).
#[cfg(not(any(target_os = "ios", target_os = "android")))]
struct HomeAsTilde<W>(W);

#[cfg(not(any(target_os = "ios", target_os = "android")))]
impl<W: std::io::Write> std::io::Write for HomeAsTilde<W> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.write_all(&crate::bug_record::report::home_as_tilde(b))?;
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}

/// How many launches' logs `logs/` keeps of each kind (players', `--shot` runs', online matches').
const KEEP_LOGS: usize = 20;

/// This launch's file in `logs/`.
static OWN: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

/// What ends a launch log's name, by kind: a player's launch has none.
const SHOT: &str = "-shot.txt";
const ONLINE: &str = "-online.txt";

/// B958: this launch played an online match: its log in `logs/` becomes `…-online.txt`, a kind of its own, so however
/// many launches come after, the newest [`KEEP_LOGS`] online ones stay (an online report's log had been pushed out).
/// The file's renamed while it's written to (`hst-log.txt`, its hard link, goes on as it was).
pub fn keep_online() {
    let mut own = OWN.lock().unwrap();
    // a `--shot` run's stays a shot run's (it mustn't push a player's online logs out)
    let Some(path) = own.as_ref().filter(|p| Kind::of(p) == Some(Kind::Player)) else { return };
    let Some(stem) = path.to_string_lossy().strip_suffix(".txt").map(str::to_owned) else { return };
    let to = std::path::PathBuf::from(format!("{stem}{ONLINE}"));
    if std::fs::rename(path, &to).is_ok() {
        if let Some(dir) = to.parent() {
            prune(dir, KEEP_LOGS, Kind::Online);
        }
        *own = Some(to);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Player,
    Shot,
    Online,
}

impl Kind {
    fn of(p: &std::path::Path) -> Option<Kind> {
        let name = p.to_string_lossy();
        if !name.ends_with(".txt") {
            return None;
        }
        Some(if name.ends_with(SHOT) {
            Kind::Shot
        } else if name.ends_with(ONLINE) {
            Kind::Online
        } else {
            Kind::Player
        })
    }
}

/// B850b: this launch's log file: a new `dir/logs/<UTC time>-<pid>.txt` each launch, the newest [`KEEP_LOGS`] of each
/// kind (players' launches, `--shot` runs) kept.
/// A player's launch also shows it as `dir/hst-log.txt` (the same file, hard-linked; the launch before's renamed to
/// `hst-log-previous.txt`); an unattended `--shot` run's is `…-shot.txt` and leaves those two alone, so a screenshot
/// run never pushes a player's log out. Where the folder takes no hard links, `hst-log.txt` is the only copy.
/// B1075: capped at [`LOG_CAP`] (an iPad's online-match log had filled the device).
pub fn launch_log(dir: &std::path::Path) -> Option<std::fs::File> {
    let f = open_launch_log(dir)?;
    if let Ok(watch) = f.try_clone() {
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(5));
            cap(&watch, LOG_CAP);
        });
    }
    Some(f)
}

/// The most a launch log grows to (give or take 5 s of writing) before it's emptied.
const LOG_CAP: u64 = 64 << 20;

/// Past `max`, the file's emptied and says so in one line; its writers append (O_APPEND), so they go on after it and
/// the log keeps its end.
fn cap(f: &std::fs::File, max: u64) {
    if f.metadata().is_ok_and(|m| m.len() > max) && f.set_len(0).is_ok() {
        let _ = std::io::Write::write_all(&mut &*f, format!("(log cut: it passed {} MB)\n", max >> 20).as_bytes());
    }
}

/// Opened to append, so [`cap`] emptying it moves every writer (dup2'd fds share it) back to the start.
fn append(p: &std::path::Path) -> Option<std::fs::File> {
    let _ = std::fs::remove_file(p);
    std::fs::OpenOptions::new().append(true).create(true).open(p).ok()
}

fn open_launch_log(dir: &std::path::Path) -> Option<std::fs::File> {
    let shot = std::env::args().any(|a| a == "--shot");
    let logs = dir.join("logs");
    let _ = std::fs::create_dir_all(&logs);
    let name = format!("{}-{}{}.txt", crate::utc_stamp::now(), std::process::id(), if shot { "-shot" } else { "" });
    let own = logs.join(name);
    let file = append(&own);
    prune(&logs, KEEP_LOGS, if shot { Kind::Shot } else { Kind::Player });
    *OWN.lock().unwrap() = file.is_some().then(|| own.clone());
    if shot {
        return file;
    }
    let path = dir.join("hst-log.txt");
    let _ = std::fs::rename(&path, dir.join("hst-log-previous.txt"));
    match file {
        Some(f) if std::fs::hard_link(&own, &path).is_ok() => Some(f),
        _ => {
            let _ = std::fs::remove_file(&own);
            *OWN.lock().unwrap() = None;
            append(&path)
        }
    }
}

/// The newest `keep` launch logs in `dir` of one kind (`--shot` runs', players' or online matches', so one kind never
/// pushes another's out) by name (a UTC time first, so by when they were made), the rest deleted.
fn prune(dir: &std::path::Path, keep: usize, kind: Kind) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut names: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| Kind::of(p) == Some(kind)).collect();
    names.sort();
    let extra = names.len().saturating_sub(keep);
    for p in &names[..extra] {
        let _ = std::fs::remove_file(p);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn launch_logs_keep_the_newest() {
        let dir = std::env::temp_dir().join(format!("hst-logs-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        for n in 0..5 {
            std::fs::write(dir.join(format!("2026-12-0{n}_00-00-00-1.txt")), "x").unwrap();
            std::fs::write(dir.join(format!("2026-12-0{n}_00-00-01-2-shot.txt")), "x").unwrap();
        }
        std::fs::write(dir.join("2026-12-00_00-00-02-3-online.txt"), "x").unwrap();
        // shot runs' logs pruned on their own: a player's are all still there; an online match's outlives both
        super::prune(&dir, 2, super::Kind::Shot);
        super::prune(&dir, 2, super::Kind::Player);
        let mut left: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        left.sort();
        assert_eq!(left, ["2026-12-00_00-00-02-3-online.txt", "2026-12-03_00-00-00-1.txt", "2026-12-03_00-00-01-2-shot.txt", "2026-12-04_00-00-00-1.txt", "2026-12-04_00-00-01-2-shot.txt"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_log_past_the_cap_is_cut() {
        let p = std::env::temp_dir().join(format!("hst-log-cap-{}.txt", std::process::id()));
        let mut f = super::append(&p).unwrap();
        std::io::Write::write_all(&mut f, &[b'x'; 3 << 20]).unwrap();
        super::cap(&f, 2 << 20);
        std::io::Write::write_all(&mut f, b"end").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "(log cut: it passed 2 MB)\nend");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn an_online_launch_keeps_its_log() {
        let dir = std::env::temp_dir().join(format!("hst-logs-online-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let own = dir.join("2026-12-06_00-00-00-1.txt");
        let mut f = std::fs::File::create(&own).unwrap();
        *super::OWN.lock().unwrap() = Some(own.clone());
        super::keep_online();
        super::keep_online();
        // renamed once, and the open file goes on writing into it
        std::io::Write::write_all(&mut f, b"after").unwrap();
        let to = dir.join("2026-12-06_00-00-00-1-online.txt");
        assert!(!own.exists());
        assert_eq!(std::fs::read(&to).unwrap(), b"after");
        assert_eq!(super::Kind::of(&to), Some(super::Kind::Online));
        *super::OWN.lock().unwrap() = None;
        let _ = std::fs::remove_dir_all(&dir);
    }
}

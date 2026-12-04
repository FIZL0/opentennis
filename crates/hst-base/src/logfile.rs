//! Desktop macOS and Linux: a launch nobody watches (from the Finder, Dock or an app menu, where stdout and stderr go
//! to /dev/null or the journal) logs into `hst-log.txt` beside settings.txt, the launch before's kept as
//! `hst-log-previous.txt` (reopening after a crash would otherwise overwrite the crash's log), with the frame-rate log
//! on: as the phones do (`android.rs`, `ios.rs`). A terminal, pipe or file on stderr keeps it.
//! Each launch's log is its own file in `logs/` too ([`launch_log`], B850b), so a `--shot` run never rotates a player's out.

use bevy::log::{BoxedFmtLayer, tracing_subscriber};
use bevy::prelude::*;
use std::os::fd::AsRawFd;

/// stdout and stderr into `dir/hst-log.txt` when nobody reads them. Call before the app's threads start.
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
pub fn layer(_: &mut App) -> Option<BoxedFmtLayer> {
    // SAFETY: isatty only reads fd 2's state
    let tty = unsafe { libc::isatty(2) } == 1;
    Some(Box::new(tracing_subscriber::fmt::Layer::default().with_ansi(tty).with_writer(std::io::stderr)))
}

/// How many launches' logs `logs/` keeps.
const KEEP_LOGS: usize = 20;

/// B850b: this launch's log file: a new `dir/logs/<UTC time>-<pid>.txt` each launch, the newest [`KEEP_LOGS`] of each
/// kind (players' launches, `--shot` runs) kept.
/// A player's launch also shows it as `dir/hst-log.txt` (the same file, hard-linked; the launch before's renamed to
/// `hst-log-previous.txt`); an unattended `--shot` run's is `…-shot.txt` and leaves those two alone, so a screenshot
/// run never pushes a player's log out. Where the folder takes no hard links, `hst-log.txt` is the only copy.
pub fn launch_log(dir: &std::path::Path) -> Option<std::fs::File> {
    let shot = std::env::args().any(|a| a == "--shot");
    let logs = dir.join("logs");
    let _ = std::fs::create_dir_all(&logs);
    let name = format!("{}-{}{}.txt", crate::utc_stamp::now(), std::process::id(), if shot { "-shot" } else { "" });
    let own = logs.join(name);
    let file = std::fs::File::create(&own).ok();
    prune(&logs, KEEP_LOGS, shot);
    if shot {
        return file;
    }
    let path = dir.join("hst-log.txt");
    let _ = std::fs::rename(&path, dir.join("hst-log-previous.txt"));
    match file {
        Some(f) if std::fs::hard_link(&own, &path).is_ok() => Some(f),
        _ => {
            let _ = std::fs::remove_file(&own);
            std::fs::File::create(&path).ok()
        }
    }
}

/// The newest `keep` launch logs in `dir` of one kind (`--shot` runs' or players', so shot runs never push a player's
/// out) by name (a UTC time first, so by when they were made), the rest deleted.
fn prune(dir: &std::path::Path, keep: usize, shot: bool) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let kind = |p: &std::path::Path| p.extension().is_some_and(|x| x == "txt") && p.to_string_lossy().ends_with("-shot.txt") == shot;
    let mut names: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| kind(p)).collect();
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
        // shot runs' logs pruned on their own: a player's are all still there
        super::prune(&dir, 2, true);
        super::prune(&dir, 2, false);
        let mut left: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        left.sort();
        assert_eq!(left, ["2026-12-03_00-00-00-1.txt", "2026-12-03_00-00-01-2-shot.txt", "2026-12-04_00-00-00-1.txt", "2026-12-04_00-00-01-2-shot.txt"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

//! B940: mod installs that don't starve the game on a slow disk (an SD card). Left alone, a big install fills memory
//! with written-but-unsaved data far faster than an SD card saves it (the Steam Deck holds back ~1.6 GB before it even
//! starts), and once it does, the game's own reads (its executable's pages) and log writes queue behind all of it: a
//! 1.6 GB pack froze the menu for 46 s. So an install thread asks for idle disk priority ([`idle_io`]) and waits for
//! its data to reach the disk every [`SETTLE_EVERY`] bytes ([`Settle`]).

use std::io::{self, Write};
use std::path::Path;

/// How much an install writes before waiting for it to reach the disk.
pub const SETTLE_EVERY: u64 = 32 << 20;
/// Or this many files, so a run of small ones never holds too many open.
const SETTLE_FILES: usize = 256;

/// An install's written files not yet known to be on disk: each starts saving as it's written, and every
/// [`SETTLE_EVERY`] bytes the install waits until they're all saved ([`Settle::settle`]), so no more than that is ever
/// queued for the disk at once.
#[derive(Default)]
pub struct Settle {
    files: Vec<std::fs::File>,
    unsaved: u64,
}

impl Settle {
    /// Writes file `p` whole ([`std::fs::write`]'s), counted.
    pub fn write(&mut self, p: &Path, b: &[u8]) -> io::Result<()> {
        let mut f = std::fs::File::create(p)?;
        f.write_all(b)?;
        self.wrote(f, b.len() as u64)
    }

    /// File `f` was written whole (`n` bytes).
    pub fn wrote(&mut self, f: std::fs::File, n: u64) -> io::Result<()> {
        start_saving(&f);
        self.files.push(f);
        self.unsaved += n;
        if self.unsaved >= SETTLE_EVERY || self.files.len() >= SETTLE_FILES { self.settle() } else { Ok(()) }
    }

    /// `n` more bytes were appended to `f`, a file still being written (a download).
    pub fn appended(&mut self, f: &std::fs::File, n: u64) -> io::Result<()> {
        self.unsaved += n;
        if self.unsaved < SETTLE_EVERY {
            return Ok(());
        }
        f.sync_data()?;
        self.settle()
    }

    /// Waits until everything written so far is on disk.
    pub fn settle(&mut self) -> io::Result<()> {
        for f in self.files.drain(..) {
            f.sync_data()?;
        }
        self.unsaved = 0;
        Ok(())
    }
}

/// Starts saving `f`'s data to disk without waiting (Linux; elsewhere [`Settle::settle`] alone does it).
fn start_saving(f: &std::fs::File) {
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        unsafe { libc::sync_file_range(f.as_raw_fd(), 0, 0, libc::SYNC_FILE_RANGE_WRITE) };
    }
    #[cfg(not(target_os = "linux"))]
    let _ = f;
}

/// The calling thread's disk reads and writes wait for everyone else's (Linux's idle I/O class, on schedulers that
/// have one, BFQ); elsewhere nothing changes. For a thread that only installs: it keeps it until it ends.
pub fn idle_io() {
    #[cfg(target_os = "linux")]
    unsafe {
        // ioprio_set(IOPRIO_WHO_PROCESS, this thread, IOPRIO_CLASS_IDLE)
        libc::syscall(libc::SYS_ioprio_set, 1, 0, IDLE);
    }
}

#[cfg(target_os = "linux")]
const IDLE: libc::c_long = 3 << 13;

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use crate::modfs;
    use std::path::{Path, PathBuf};

    /// Pages of `p` in memory not yet on disk (dirty or being written), by `cachestat` (Linux 6.5+); `None` without it.
    fn unwritten(p: &Path) -> Option<u64> {
        use std::os::fd::AsRawFd;
        let f = std::fs::File::open(p).ok()?;
        let range = [0u64, 0];
        let mut st = [0u64; 5];
        // cachestat is 451 on every architecture
        let r = unsafe { libc::syscall(451, f.as_raw_fd(), range.as_ptr(), st.as_mut_ptr(), 0) };
        (r == 0).then(|| st[1] + st[2])
    }

    #[test]
    fn idle_io_is_this_threads_only() {
        let get = || unsafe { libc::syscall(libc::SYS_ioprio_get, 1, 0) };
        let before = get();
        let ours = std::thread::spawn(move || {
            super::idle_io();
            get()
        })
        .join()
        .unwrap();
        assert_eq!(ours >> 13, 3, "idle class");
        assert_eq!(get(), before, "the calling thread keeps its own");
    }

    fn files(d: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            if e.path().is_dir() {
                files(&e.path(), out);
            } else {
                out.push(e.path());
            }
        }
    }

    /// Installing a 128 MB texture pack never has more than ~32 MB of it waiting to be written: the rest of the game's
    /// reads and writes don't queue behind it on a slow disk.
    #[test]
    fn install_keeps_unwritten_data_small() {
        // on a real disk (temp_dir may be tmpfs, which is never written): beside the test binary
        let t = std::env::current_exe().unwrap().parent().unwrap().join(format!("hst-b940-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(&t).unwrap();
        let Some(_) = unwritten(&std::env::current_exe().unwrap()) else {
            return hst_data::fixture::skip("no cachestat (Linux before 6.5)");
        };
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut noise = |n: usize| -> Vec<u8> {
            (0..n / 8)
                .flat_map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    seed.to_le_bytes()
                })
                .collect()
        };
        let json = br#"{"standard": 1, "kind": "textures", "id": "big_pack", "name": "Big Pack"}"#.to_vec();
        hst_data::texhash::write_png(&t.join("t.png"), 1, 1, &[1, 2, 3, 4]).unwrap();
        let png = std::fs::read(t.join("t.png")).unwrap();
        let mut parts: Vec<(String, Vec<u8>)> = vec![("mod.json".into(), json), ("textures/COURT/x.0-00000000000000aa.png".into(), png)];
        parts.extend((0..128).map(|i| (format!("textures/COURT/part{i}.tm2"), noise(1 << 20))));
        let zip = modfs::zip(&parts.iter().map(|(n, b)| (n.as_str(), &b[..])).collect::<Vec<_>>(), false, 0o100644);
        drop(parts);
        let zip_path = t.join("big.zip");
        std::fs::write(&zip_path, &zip).unwrap();
        drop(zip);
        std::fs::File::open(&zip_path).unwrap().sync_all().unwrap();
        let root = t.join("mods");
        let job = {
            let (zip_path, root) = (zip_path.clone(), root.clone());
            std::thread::spawn(move || modfs::install_file(&zip_path, &root, None, None))
        };
        let mut peak = 0;
        while !job.is_finished() {
            let mut fs = Vec::new();
            files(&root.join(".import"), &mut fs);
            peak = peak.max(fs.iter().filter_map(|p| unwritten(p)).sum::<u64>() * 4096);
        }
        let m = job.join().unwrap().unwrap();
        let mut fs = Vec::new();
        files(&m.dir, &mut fs);
        let left = fs.iter().filter_map(|p| unwritten(p)).sum::<u64>() * 4096;
        std::fs::remove_dir_all(&t).unwrap();
        eprintln!("peak unwritten {} MB, after install {} MB", peak >> 20, left >> 20);
        assert!(peak <= 40 << 20, "{} MB of the install waited to be written at once", peak >> 20);
        assert_eq!(left, 0, "the installed mod is all on disk");
    }
}

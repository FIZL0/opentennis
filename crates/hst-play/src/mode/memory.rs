//! B1041: memory at a mode switch, for 1 GB devices. glibc keeps what a mode freed (the menu's sheets, a start's
//! decode buffers) in its heap for later, and on a 1 GB handheld the next mode's start then runs the system out of
//! memory: [`trim`] hands it back. With the frame-rate log on (`HST_FPS`), [`Step`] logs which start step took memory
//! (Linux, Android).

/// Hands the heap's free memory back to the system (glibc; elsewhere nothing), logging what it gave with `HST_FPS`.
pub(super) fn trim() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        unsafe extern "C" {
            fn malloc_trim(pad: usize) -> i32;
        }
        let before = crate::fps_log().then(crate::stall::memory);
        // SAFETY: glibc's own call, no pointers
        unsafe { malloc_trim(0) };
        if let Some((anon0, _, avail0)) = before {
            let (anon, _, avail) = crate::stall::memory();
            crate::stall::diag!("trim: game {:+} MB own ({anon} MB), system {avail} MB available ({:+})", anon as i64 - anon0 as i64, avail as i64 - avail0 as i64);
        }
    }
}

/// The memory before a start step, with `HST_FPS` (Linux, Android).
pub(super) struct Step(#[cfg(any(target_os = "linux", target_os = "android"))] Option<(u64, u64, u64)>);

impl Step {
    pub(super) fn before() -> Self {
        Step(
            #[cfg(any(target_os = "linux", target_os = "android"))]
            crate::fps_log().then(crate::stall::memory),
        )
    }

    /// After the step: logs it when the game's own memory moved 4 MB or the system lost 8 MB. Characters load on
    /// other threads meanwhile, so a step's change includes theirs.
    pub(super) fn after(self, name: impl FnOnce() -> String) {
        #[cfg(any(target_os = "linux", target_os = "android"))]
        if let Some((anon0, _, avail0)) = self.0 {
            let (anon, file, avail) = crate::stall::memory();
            if anon.abs_diff(anon0) >= 4 || avail0.saturating_sub(avail) >= 8 {
                crate::stall::diag!("start mem: {} game {:+} MB own ({anon} MB) + {file} MB mapped, system {avail} MB available ({:+})", name(), anon as i64 - anon0 as i64, avail as i64 - avail0 as i64);
            }
        }
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        let _ = name;
    }
}

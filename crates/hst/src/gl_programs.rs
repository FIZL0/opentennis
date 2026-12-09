//! B1039: linked GL programs kept on disk between launches. The vendored wgpu-hal's GL backend keeps each linked
//! program in the folder `WGPU_GL_PROGRAM_CACHE` names (`third_party/wgpu-hal/src/gles/device.rs`); this points it at
//! the game's data folder, one folder per build, and deletes the other builds' folders. Drivers with no shader cache
//! of their own (the Mali blob: ~1 s a pipeline) then compile a program once per build instead of once per launch, so
//! the first match of a launch stops freezing. Only the GL backend reads the variable: Vulkan, Metal and DX12 keep
//! their own pipeline caches.

use std::path::{Path, PathBuf};

const VAR: &str = "WGPU_GL_PROGRAM_CACHE";

/// The data folder's subfolder the programs go in, one folder per build under it.
pub const FOLDER: &str = "gl-programs";

/// Point the GL program cache at `base`/`build` and delete everything else in `base`, unless the variable is
/// already set (a launcher's folder, or empty: no cache). Call before the renderer starts.
pub fn setup(base: &Path, build: &str) {
    if std::env::var_os(VAR).is_some() {
        return;
    }
    let dir = build_folder(base, build);
    prune(base, &dir);
    // SAFETY: called from `main` before the app (and its render, audio and task threads) starts, as `render_mode`
    unsafe { std::env::set_var(VAR, &dir) };
}

/// `base`/`build`, the build id ("2.3.0 f732635+") made a plain folder name.
fn build_folder(base: &Path, build: &str) -> PathBuf {
    base.join(build.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect::<String>())
}

/// Delete every entry of `base` but `keep` (older builds' programs, a driver's left-over temporary files).
fn prune(base: &Path, keep: &Path) {
    let Ok(entries) = std::fs::read_dir(base) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p == keep {
            continue;
        }
        let _ = if e.file_type().is_ok_and(|t| t.is_dir()) { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_build_id_makes_a_plain_folder_name() {
        assert_eq!(build_folder(Path::new("d"), "2.3.0 f732635+"), Path::new("d").join("2_3_0_f732635_"));
        assert_eq!(build_folder(Path::new("d"), "../x"), Path::new("d").join("___x"));
    }

    #[test]
    fn other_builds_programs_are_deleted_and_this_builds_kept() {
        let base = std::env::temp_dir().join(format!("hst-gl-programs-{}", std::process::id()));
        let keep = build_folder(&base, "2.3.0 new");
        let old = build_folder(&base, "2.2.0 old");
        for d in [&keep, &old] {
            std::fs::create_dir_all(d).unwrap();
            std::fs::write(d.join("0123456789abcdef.bin"), b"prog").unwrap();
        }
        std::fs::write(base.join("stray.tmp"), b"x").unwrap();
        prune(&base, &keep);
        assert!(keep.join("0123456789abcdef.bin").is_file());
        assert!(!old.exists() && !base.join("stray.tmp").exists());
        std::fs::remove_dir_all(&base).unwrap();
    }
}

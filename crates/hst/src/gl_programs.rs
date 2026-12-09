//! B1039: the GL ES renderer's linked shader programs kept on disk, in the game data folder's `cache/gl-programs/<build>/`,
//! so a launch reloads them instead of compiling every one again. Mali's GL driver (the handhelds' fbdev path, M155)
//! keeps no shader cache of its own: ~1 s a program, a ~20 s freeze in the first match of every launch (R23, patch 4).
//! The cache itself is in wgpu's GL ES backend (`third_party/wgpu-hal`, `gles/device.rs`), which reads the folder from
//! [`VAR`]; Vulkan, Metal and DX12 never read it. A file is named by its GLSL and the driver, so a driver update
//! compiles anew; each build gets a folder of its own and the other builds' folders are deleted at start, so the cache
//! doesn't grow with every update.

use std::path::{Path, PathBuf};

/// The folder wgpu's GL ES backend keeps linked programs in; set empty, no cache.
const VAR: &str = "WGPU_GL_PROGRAM_CACHE";

/// Before the renderer starts (it reads [`VAR`] once): unless [`VAR`] is set already (a folder of the player's, or empty
/// for none), this build's folder in `cache/gl-programs`, with every other build's deleted.
pub fn use_data_folder(cache: &Path, build: &str) {
    if std::env::var_os(VAR).is_some() {
        return;
    }
    let root = cache.join("gl-programs");
    let dir = build_folder(&root, build);
    let gone = prune(&root, &dir);
    if gone > 0 {
        eprintln!("gl programs: {gone} other build(s)' programs deleted from {}", root.display());
    }
    // SAFETY: called from `start`, before the app (and its render, audio and task threads) starts, as render_mode's
    unsafe { std::env::set_var(VAR, &dir) };
}

/// `build`'s folder in `root`: its id ("0.9.3 1a2b3c4"), a file name of letters, digits, dots and dashes.
fn build_folder(root: &Path, build: &str) -> PathBuf {
    root.join(build.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' { c } else { '-' }).collect::<String>())
}

/// Deletes everything in `root` but `keep`; how many went.
fn prune(root: &Path, keep: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(root) else { return 0 };
    let mut gone = 0;
    for e in entries.flatten() {
        let path = e.path();
        if path == keep {
            continue;
        }
        let removed = if e.file_type().is_ok_and(|t| t.is_dir()) { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
        match removed {
            Ok(()) => gone += 1,
            Err(err) => eprintln!("gl programs: can't delete {}: {err}", path.display()),
        }
    }
    gone
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_folder_is_a_plain_name() {
        let root = Path::new("cache/gl-programs");
        assert_eq!(build_folder(root, "0.9.3 1a2b3c4+"), root.join("0.9.3-1a2b3c4-"));
        assert_eq!(build_folder(root, "0.9.3 ../x"), root.join("0.9.3-..-x"));
    }

    #[test]
    fn prune_keeps_only_this_build() {
        let root = std::env::temp_dir().join(format!("hst-gl-programs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (old, ours) = (build_folder(&root, "0.9.2 aaaa"), build_folder(&root, "0.9.3 bbbb"));
        for d in [&old, &ours] {
            std::fs::create_dir_all(d).unwrap();
            std::fs::write(d.join("0123456789abcdef.bin"), b"\x01\0\0\0prog").unwrap();
        }
        std::fs::write(root.join("stray.tmp1"), b"").unwrap();
        assert_eq!(prune(&root, &ours), 2);
        assert!(!old.exists() && !root.join("stray.tmp1").exists());
        assert!(ours.join("0123456789abcdef.bin").is_file());
        // nothing there yet: nothing to do
        assert_eq!(prune(&root.join("missing"), &ours), 0);
        let _ = std::fs::remove_dir_all(&root);
    }
}

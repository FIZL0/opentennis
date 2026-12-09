# T130: SDL3 C build after GCC 16.2 / glibc 2.44

The SDL3 C build (sdl3-src 3.4.20 via sdl3-sys 0.7.3) failed after the GCC 16.2 / glibc 2.44 update. SDL_posixprocess.c
calls `posix_spawn_file_actions_addchdir`, which glibc 2.44's spawn.h no longer declares (only the `_np` variant).

- Root cause is not SDL itself. SDL's CMake checks for both symbols and maps the plain name to `_np` when only `_np`
  exists. The failing target dirs had a CMakeCache.txt configured under the old toolchain with
  `HAVE_POSIX_SPAWN_FILE_ACTIONS_ADDCHDIR=1` cached. Cargo reuses that cache, so the check never re-ran.
- A fresh build of the same 3.4.20 in a clean target dir configures `ADDCHDIR` empty and `ADDCHDIR_NP=1`, and builds fine.
- Stale caches with `=1` were found in the main checkout's target/debug and target/release, and in slots s1-s3 (debug),
  merge, merge2 and fix1.

Fix: Cargo.lock bump sdl3-sys 0.7.3+SDL-3.4.20 → 0.7.4+SDL-3.4.22 (sdl3-src 3.4.20 → 3.4.22). The new version gets a
new build-script dir hash, so every target dir configures CMake fresh and detects the right symbol. SDL 3.4.22's
posixprocess.c keeps the same addchdir handling; its other changes are fork+pid pipe instead of vfork and ECHILD
handling in waitpid. No CFLAGS define was added. Cargo.toml and tools/check.sh are unchanged (the version requirement
"0.7" already allows 0.7.4).

Verified:
- `cargo build -p sdl3-sys` in a clean scratch target: 3.4.20 and 3.4.22 both build.
- `tools/check.sh -p hst-base sdl` in s1, whose old cache had `=1`: TESTS PASSED, 4 tests. Its new cache has ADDCHDIR empty.

Caveat: if a future toolchain change flips the symbol again, the same stale-cache failure can return in target dirs built
before it. The fix then is `cargo clean -p sdl3-sys` in the affected target dir.

## Not verified / not 1:1

none (build-only change, no gameplay). The old 3.4.20 stale-cache build was not re-run to watch it fail again.

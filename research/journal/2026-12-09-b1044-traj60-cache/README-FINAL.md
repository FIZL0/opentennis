# B1044 — Keep the European disc's 60 Hz shot tables on disk (FINAL)

Follow-up to the PortMaster patch review, `research/journal/2026-12-09-r23-portmaster-patches/README-FINAL.md`, section 13
(traj-cache). Task: "Keep the European disc's 60 Hz shot tables on disk".

## Problem
- On the European disc (SCES-54535) every launch re-solves each character's `TRAJ` archive at 60 Hz (M170's
  `regen::rewrite`). Only an in-memory map kept the result, so each run paid about 1.5–1.9 s per archive on a desktop.
  The PortMaster author reports minutes on a 4-core A35 handheld.
- The PortMaster patch cached to a cwd-relative `cache/traj60/`, keyed only by archive and disc hash, and trusted any
  file it found. Rejected as written: it litters wherever the game starts, a stale solver would keep serving old tables,
  and a cut-short file would be played.

## Reproduced (before)
- Main `00b80b3e`, release build, `TRAJ00A` of SCES-54535, two separate processes. Both rebuilt, and nothing was written
  to disk:
  - `LAUNCH rebuilt=true took 1.889 s`
  - `LAUNCH rebuilt=true took 1.517 s`
- Capture: `context/b1044/before.txt`.

## Change
Code in `crates/hst-sim/src/shot/powered/regen.rs`:
- `cache_in(dir)` names the kept-tables folder once per run. A second call is ignored.
- `stored()` reads a kept file `<ARCHIVE>-<disc hash>-<SOLVER>.bin` if it is sound. Otherwise it rebuilds and writes the
  file with a temp file and a rename, so a file is never half-written.
- Disc hash: the hash of the archive bytes combined with the program (`GAME.BIN`) bytes that the shot records come from.
  A changed disc or a changed archive never finds an old file.
- `SOLVER`: a compile-time FNV hash of the rebuild's own sources (`regen.rs`, `powered.rs`, `shot.rs`, `ball.rs`,
  `params.rs`, `ps2.rs`, and `hst-data`'s `exe.rs`) plus `Cargo.lock`. This catches float and maths library version bumps.
  It was chosen over a hand-kept version constant because a forgotten bump would serve stale tables and desync netplay
  peers. Cost: any edit to those files, even a comment, means one rebuild per archive after the update.
- File header: magic bytes, payload length, FNV-64 checksum (all little-endian). A short, grown, edited or foreign file
  is rebuilt and written over.

Wiring in `crates/hst/src/main.rs` `start()`:
`hst_sim::shot::regen::cache_in(store::path(&args.iso, "cache/traj60"))`. On desktop this is the game data folder, beside
`settings.txt`. On Android and iOS it is the app folder beside the disc. The web build keeps no cache (no file system
there) and rebuilds on every page load, as before.

## Tests
In `regen/tests.rs`:
- `kept_file_checks_length_and_checksum`: a short, grown or edited file is refused.
- `kept_file_name_has_every_key`: the file name carries the archive, the disc hash and the solver hash. No disc needed.
- `cache_hit_equals_fresh_rebuild` (European fixture): the kept file equals a fresh rebuild byte for byte. Exactly one file
  is left and no temp file. A cut-short file is rebuilt and written over whole.

`tools/check.sh -p hst-sim regen`: 6 tests passed.

## After
- Cache hit: 1.3 ms, against a rebuild of about 1.5–1.9 s per archive on desktop.

## Why it stays bit-exact
- The cache stores exactly what the same code returns for the same inputs.
- The US disc never reaches it: `rewrite` only acts on regenerated (50 Hz) releases.
- The online digest reads the disc's own bytes, which are untouched.
- Gameplay is unchanged, so there is nothing new to match against the original.

## Not verified / not 1:1
- Not timed on an ARM handheld (no hardware here). The minutes-long figure is the PortMaster author's, not ours.
- The web build keeps no cache.
- A hand-forged file with a correct checksum would still be trusted. FNV is an integrity check, not a signature.
- The dependency key is the whole `Cargo.lock`, so any dependency bump costs one rebuild per archive.
- Kept files from earlier solver versions are not deleted.
- Only the game's own start-up (`start()` in `crates/hst/src/main.rs`) names the folder. The headless match path
  (`hst-play`, used by the shot/test tools) and the rules test still rebuild every run, as before.
- The "disc hash" in the key is a hash of the disc bytes the rebuild reads (the archive and the program), not of the
  whole disc image. Hashing the image would mean reading over a gigabyte at every start.

## Review
The spec review found that the solver hash left out sources the rebuild depends on. The fix adds the VU0, maths,
court-lines and world modules and the archive writer to the hash. It also found that the disc test ran three
rebuilds; it now runs two (2.3 s).

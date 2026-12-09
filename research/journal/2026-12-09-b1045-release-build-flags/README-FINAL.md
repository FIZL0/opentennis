# B1045 — release build flags and Bevy feature trim (FINAL)

Source: R23 (MonkeyX's PortMaster recipe, `build.sh`), section 14 of
`research/journal/2026-12-09-r23-portmaster-patches/README-FINAL.md`. The task was an audit of two items from that
recipe: trimming Bevy's features, and fat LTO with one codegen unit for release builds on desktop, Android and iOS.

## Outcome
- **Landed: the Bevy feature trim.** Desktop, Android and iOS release builds are 9–10 % smaller, and the desktop menu
  and match run looks the same as before.
- **Not landed: fat LTO + codegen-units=1.** The desktop link was killed six times at about 8–9 GB, so
  its size and speed were never measured. Follow-up filed (see Reproduction).
- **Not landed: `panic=abort`.** `hst-base/src/mods.rs` runs mod code under `catch_unwind`; abort would turn a mod panic
  into a crash.

## What changed
- `Cargo.toml` (workspace): the `bevy` feature list is trimmed. It is based on the PortMaster list, but keeps
  `default_font`, because the fps counter's text uses `TextFont::default()`.
  - Dropped: `sysinfo_plugin`, `scene`, `bevy_gltf` and `gltf_animation` (mods' `.glb` files are read by our own code
    through the `gltf` crate), `bevy_animation`, `bevy_curve`, `bevy_gizmos` (and its render part), `bevy_anti_alias`,
    `smaa_luts`, `tonemapping_luts` (every `Camera3d` sets `Tonemapping::Linear` or `None`), `ktx2`, `zstd_rust`,
    `hdr` (image format), `morph_animation`, `vorbis` (mod BGM and ambience are read as WAV only by `Track::read` in
    hst-base; a `.ogg` was never decodable), and mesh and sprite picking. `ui_picking` is kept.
- `Cargo.lock`: 111 lines fewer (bevy_gltf, ktx2, lewton, ruzstd, sysinfo and their dependencies).
- `Cargo.toml` `[profile.release]`: a comment explains why there is no `lto`, `codegen-units` or `panic=abort`.

## Measurements

Desktop Linux x86_64 release build (no sccache, fresh target dirs; shared 16-core, 30 GB machine):

| Build | Build time | Raw size | Stripped size | vs stock (stripped) |
|---|---|---|---|---|
| stock | 307 s | 287.6 MB | 174.6 MB | — |
| trimmed | 377 s (noisy) | 261.4 MB | 159.0 MB | −9.0 % |
| trimmed + thin LTO | 319 s | 264.9 MB | 165.3 MB | −5.3 % (+4 % vs trimmed) |
| trimmed + fat LTO + codegen-units=1 | not finished | — | — | — |

Build times are noisy because other agents were compiling. `hst` rustc peak with thin LTO was about 3.6 GB.

Other targets (stripped shipping libraries):

| Target | Stock | Trimmed | Change |
|---|---|---|---|
| Android arm64 `.so` | 155.4 MB | 140.6 MB | −9.5 % |
| iOS aarch64 | 134.6 MB | 122.2 MB | −9.2 % |

Both built. `wasm32` (WebGL2 and webgpu features) and `cargo check --workspace --tests` pass with the trimmed features.

Speed: `tools/bench.sh` with `HST_SLOW=1` (2-core limit), a 4-bot doubles match on court 1, 50 s, two interleaved
rounds. Median CPU ms/frame over the 5–45 s window:

| Build | Round 1 | Round 2 |
|---|---|---|
| stock | 3.29 | 3.33 |
| trimmed | 3.54 | 6.57 |
| trimmed + thin LTO | 2.93 | 4.87 |

Round 2 was disturbed by other agents' load (fps fell to 120–180 in the trimmed and thin runs). Conclusion: no difference above the noise on this shared machine.
Startup: pipelines compiled earlier in the trimmed run (first prepass pipeline at 1.26 s against 2.21 s); one sample.
The only log messages were ALSA POLLERR warnings, present in both builds.

Menu and match run (desktop): `tools/shot.sh` with `HST_KEYS` pressing Enter every 3 s, from the title through
character select into a match; 14 shots plus a final one, stock against trimmed.
- Title, roster and ready screens: pixel-identical (ImageMagick AE, 2 % fuzz: 0 to 3.4k px of 2.4 M).
- Match shots differ only because "Random" picked a different court in each run.
- Fixed-court match (`--play --stage 1 --court 1 --chars 0,1,2,3`, `HST_WEATHER_SEED=1234`, 6 s): trimmed against
  stock 17 px differ; thin LTO against stock 159 px (frame timing).

## Method
- Stock = the workspace `Cargo.toml` and `Cargo.lock` from main; trimmed = this branch. Fresh target directories for
  each build, on the same machine.
- Size: `ls -l` on the release binary or library, raw and after `strip`.
- Speed: `tools/bench.sh` with `HST_SLOW=1`, two interleaved rounds, median of the CPU ms/frame column.
- Screens: `tools/shot.sh` with the same key script for both builds; compared with ImageMagick `compare -metric AE -fuzz 2%`.

## Reproduction
This was an audit, not a bug. Its "before" is the stock build's numbers and its "after" is the trimmed build's.
- Size: build `--release` on main and on this branch, compare the binary size before and after `strip`.
- Speed: `HST_SLOW=1 tools/bench.sh` on each build, same 4-bot doubles match, two rounds, interleaved.
- Screens: `HST_KEYS` menu run with `tools/shot.sh` on each build, then `compare` per shot.
- Fat LTO + codegen-units=1: follow-up task filed with `agent-runner plan add B ... --after B1045`. It must run on a
  machine with memory to spare, because the link was killed at about 8–9 GB.

## Not verified / not 1:1
- **Fat LTO + codegen-units=1**: size and speed not measured. The link was killed six times (two in the first batch, on
  stock and trimmed; three retries in the agent sandbox; one outside it) at a sampled 7.6–8.8 GB, once with memory
  pressure near zero. The machine had 11–15 GB available, 38 GB swap partly used, and
  systemd-oomd active (60 % pressure limit). The real peak is probably above the sampled value. The cause of the kill
  is not confirmed (no kernel log access). No LTO variant was built for Android or iOS. Follow-up: B1055.
- **Android and iOS devices**: built only, not run (no device in an unattended run). Their menu and match runs were not
  done; the desktop run is the only one.
- **Speed**: the A/B is noisy on a shared machine. Differences under about 10 % cannot be resolved here.
- **Windows and macOS builds**: not measured.
- **Third-party mods**: mod content with `.hdr` or `.ktx2` images, or glTF animation, is not supported by our mod
  loader anyway, so nothing is lost by the trim. No third-party mods were run.
- **Mod Ogg music**: a court mod's `sound/bgm.ogg` is looked for but the music reader only reads WAV, so it never
  played before or after this change (filed as B1054).

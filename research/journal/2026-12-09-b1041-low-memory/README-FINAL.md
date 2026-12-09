# B1041 — low-memory devices (R23 patches 7, 9, build.sh), FINAL

Task from the R23 review (`../2026-12-09-r23-portmaster-patches/README-FINAL.md`, patches 7 and 9 and `build.sh`'s
`low_memory()` / `KEEP_*` items). Branch `task/B1041`. The 1 GB handheld report it answers: a match load runs out of
memory there. No such device is here, so that bug was **not reproduced**.

## What landed (code)
- **Detection** — `textures::low_memory()` (`crates/hst-base/src/textures.rs`): phones as before; any other native
  machine counts as low-memory when `/proc/meminfo` MemTotal is under 1536 MB (`small_ram`, `mem_total_mb`), read once.
  This replaces the PortMaster `build.sh` sed that made it true on every aarch64 Linux. The task said "under 2 GB", but
  a 2 GB board reports about 1.9 GB MemTotal and a 1 GB board about 0.95 GB (kernel reserve), so the line is 1.5 GB.
  Unknown size (0) is not low. `HST_LOW_MEMORY=1/0` still overrides. Test: `low_memory_follows_installed_ram`.
- **Menu art scale at run time** — `menu_art::art_k()` returns K (4), or K/2 when `low_memory()`. Every rebuilt sheet,
  wall, pill, mip chain and `textures::ours` scale in `menu_art.rs` uses it. The `K` const stays for `glyph_sheet` and
  `name_tags`, which pick their own scale (the glyph sheet already halves under low memory since B644). Patch 7's
  glyph-sheet edit is skipped, as the R23 review said.
- **Trim** — `malloc_trim(0)` (glibc only) after each mode teardown and after each mode start finishes. New module
  `crates/hst-play/src/mode/memory.rs` (`trim`, `Step`).
- **Memory log (patch 9)** — on Linux and Android: `stall::memory()` (RssAnon, RssFile, MemAvailable). A "memory at N s"
  line every 5 s sits next to the "textures held" line; "start mem:" is printed per start step that moves the game's
  memory by 4 MB or more or the system's available memory by 8 MB or more; a "trim:" line follows. All of it only with
  `HST_FPS` (or the phones' `FPS_LOG`, `fps_log()`).
- **Select-screen previews** — `KEEP_MODELS` / `KEEP_PNGS` go from 6 / 48 to 3 / 12 when `low_memory()`
  (`kept()` in `crates/hst/src/play/main_menu/previews.rs`). Cards in use are never dropped.

## Evidence (desktop only)
Setup: 16 GB, Wayland, release builds, `HST_FPS=1 HST_LOW_MEMORY=1` standing in for the 1 GB detection, title to main
menu with `HST_KEYS`, 40 s run. Captures are in `context/b1041/` (not in git).

- **Before** (main before this change, v2.3.0-9c87dfa): no memory or trim lines in the log; menu art rebuilt at 4×
  regardless; textures held at the main menu 333, 141.1 MB; largest menu sheet 1024×2048, 3 mips, 11.0 MB.
- **After** (`task/B1041`): "trim: game -5 MB own" after the menu start; "start mem:" lines such as
  `main_menu::backdrop::load` +14 MB and `setup::read_sheets` +21 MB; "memory at 5 s: game 207 MB own + 142 MB mapped
  files"; textures held 333, 131.1 MB (the 11 MB sheet is gone from the top list).
- Main menu screenshot before and after: same layout, labels still sharp at a 1280-class window.

## Not verified / not 1:1
- **No run on a 1 GB handheld, Android or iOS.** The MemTotal threshold, the trim gains and the ~46 MB / ~35 MB savings
  (MonkeyX's figures) are unmeasured there. Desktop only, with `HST_LOW_MEMORY=1` forcing the path.
- The Android memory log was not compiled for an Android target here (cfg read only). Trim is glibc only, so Android
  (bionic) and iOS get no trim.
- Half-scale menu art was looked at only on the main menu at desktop size: not on a phone or tablet, and not on every
  menu screen (Settings, select screens, pop-ups).
- The select-screen caps of 3 / 12 were not exercised (no scroll run with `HST_LOW_MEMORY=1`).
- Mode switch from menu to match: trim not captured. The run covered the first mode start's trim only; the same
  function runs after teardown.
- Gameplay: untouched (no sim code), so no replay run was needed.

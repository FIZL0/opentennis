# B959 (and B961): online matches started from the command line ignored the frame limit

Online matches started with `hst net … --play` ran uncapped, even with `--fps 120` on the command line. Offline
`--play` honoured the flag. Fixed in `crates/hst/src/main.rs`.

## What was asked

- B959 and B961 said online runs launched with `--fps 120` logged "fps cap 120" yet ran at 240 fps. Offline honoured
  `--fps 120`.
- Correction to the B958 journal: its online logs say "fps cap 0", not "fps cap 120". Its "fps cap 120" lines were
  the offline runs.

## Reproduction

- Reproduced: yes.
- Setup: local host and join on this desktop (240 Hz monitor).
  - `hst net host doubles --bots --relay off --play <iso> --fps 120 --no-vsync --windowed --games 4`
  - `hst net join <code> …` with the same flags.
  - `HST_FPS=1` on both. Script: `context/b961/run.sh`. Outputs: `context/b961/` (git-ignored).

Before (`context/b961/before-120`):

- Both logged "graphics at match start: … fps cap 0".
- Both held 240.0 fps: uncapped, with vsync on. The command line said 120 and no vsync.

After:

- `--fps 120`: both log "fps cap 120" and hold 120.0 fps.
- `--fps 60`: both log "fps cap 60" and hold 60.0 fps.

## Cause

- `hst net … --play` runs its match as a menu match (`match_mode` in `crates/hst/src/main.rs`).
- That path builds a fresh Graphics from the match's flags.
- The command-line path passed `netplay::flags(&room, &me, &devices, &[])`: no graphics flags. The match got the
  defaults (uncapped, vsync on) and replaced the command line's graphics.
- Because `--play` is split off the `net` arguments, the run also counted as a menu run. It read settings.txt's
  graphics over the command line's.

## Changes

- `crates/hst/src/main.rs`:
  - New `cli_match_flags` gives the command line's graphics flags, plus `--no-upscale` and `--music`. This is the
    same set the menu's settings give a match (`Settings::flags`).
  - The `net … --play` path passes these to `netplay::flags`.
  - A pending `net … --play` no longer reads settings.txt's graphics over the command line. This matches offline
    `--play`.
- Test: `net_play_keeps_the_command_lines_graphics` (hst crate).
- Netplay (49) and rollback (9) tests of hst-play pass.

## Not verified / not 1:1

- Menu online matches (the lobby's launch) were not run here. Driving two lobbies unattended is heavy. By the code,
  they already pass `menu.settings.flags()`, which carry the frame limit, so they were not affected.
- Phones were not tested: no device attached. The phone apps start online matches from the menus, not from this
  command line.
- Nothing to compare against the original: the frame limit is a remaster setting.

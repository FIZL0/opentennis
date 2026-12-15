# V12: release 2.5.0

Version 2.5.0, a minor bump (not patch): many new features have landed since v2.3.0 (919 non-merge commits), among
them instant replays back on, the touch and phone UI overhaul, account code with cloud save, and a new logo. The
notes are in `/home/ryha/runs/opentennis/s1/context/v12/notes.md` (79 lines, the list passed to the release as
published); they are not copied here.

- The cancelled V11 had already bumped the workspace Cargo.toml to 2.5.0 ("Release v2.5.0", 48df5c7a) but never
  tagged or published it. No v2.5.0 tag or draft existed, so this task published 2.5.0. The wip/V11a1 branch held only
  a dev-stats commit, which release.sh regenerates, so it was not used.
- The project has no CHANGELOG.md: release.sh writes the "New in" list from the commit subjects, so the brief's
  CHANGELOG step does not apply.
- Screenshots (AGENT.md release rule): retaken with the current build at 1920x1080 (`HST_SIZE` "1200 675"), JPEG q85,
  stripped, under the same file names: menu-title, menu-main, menu-chars, menu-courts, menu-umpires, menu-lobby. The
  HST_MENU screens were press, main, roster4 (30 s), courts-mod, umpires-mod and lobby-bot, run through
  `tools/shot.sh`. The shot folder was context/v12/disc, with symlinks to the main checkout's disc, mods and cache and
  its own settings.txt (hst-hd pack, render scale 100, high shadows, 4x AA, no fps counter), because the main
  checkout's settings.txt is low quality. Committed in b6cfa452.
- The match shots (serve, rally-grass, rally-autumn) were compared with a fresh CPU-vs-CPU grass doubles burst
  (context/v12/r1). The in-match HUD looks the same and the old frames have better compositions, so they were kept.
  hero, cast, celebrate-*, closeup-*, mod-*, phone and portmaster have no menus or HUD and were kept as they were.
- Notes: a dry run (`tools/release.sh 2.5.0 dry`) wrote the Claude-simplified list. It was saved to
  context/v12/notes.md with two mod mentions removed (the "Mods" list in the finger-scroll line, and "with a texture
  pack"), then passed through HST_RELEASE_NOTES. THANKS="monkeyx-net" added the speed and PortMaster contributor;
  release.sh found @xulthikrorth-hue itself. Body: "Thanks to @xulthikrorth-hue, @monkeyx-net".
- Command: `CARGO_BUILD_JOBS=4 HST_RELEASE_NOTES=… THANKS=monkeyx-net tools/release.sh 2.5.0 publish` from this
  worktree (with `env -u HST_BG -u HST_PCSX2`), as V10 did. The full comparison against the original passed (401
  tests). The first try succeeded. The release commits are "Dev stats for v2.5.0" (28c4a3f0, the tag target); no new
  version commit was needed.
- Result: `gh release view v2.5.0` shows it published as Latest (not draft, not pre-release) with 16 assets at
  2026-12-13 20:10 UTC. The FIZL0/apps source rebuild was triggered (run 49157879975). The release-triggered pages
  run is 49157881033: result passed (the push-triggered ci run 49157850710 passed too).

## Not verified / not 1:1

none (release only; no gameplay change). The screenshots are our own menus and HUD, not compared with the original
(the front end does not have to match it, so no proof is needed).

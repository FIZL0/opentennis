# V14: release 2.5.2

Release 2.5.2 from main, with the human-like CPU work left out.

- Checked: main since v2.5.1 has no human-like CPU code. The F112, F112a, F112b, F112c, F117 and F149 commits on main
  touch only journal and plan files; their code lives on concept/human-bot and its own branches. No wip/F112*, F117 or
  F149 branch was merged.
- An earlier cancelled attempt (wip/V14) had only the version bump and a dev-stats commit. The version bump was
  cherry-picked as "Release v2.5.2" (1cb7878c). release.sh writes the dev stats again itself.
- Screenshots: the six menu shots (title, main menu, character, court and umpire select, online lobby) were retaken
  with V12's method (context/v14/menu.sh, 1920x1080, the context/v12/disc settings with the hst-hd pack) and compared
  side by side with the committed ones (context/v14/cmp-*.jpg). The only difference is the version stamp on the title
  and main menu. Those two were retaken after the version bump so they show v2.5.2 and are committed (89f53726); the
  other four stay as they were. The match, hero, cast and other shots have no menus and were kept.
- Notes: a dry run gave 7 player lines (instant replay fixes, ace replays, web disc import, touch pad on pause, touch
  character select, Local chip, graphics settings help). None names a mod or the human-like CPU. B1168a landed after
  that, so one more line was added: the ball is as bright as the original's on every court (court 7 looked dull).
  That makes 8 lines. The notes file used is context/v14/notes2.md, a copy of context/v14/notes.md plus that line.
  It was passed with HST_RELEASE_NOTES so a rerun cannot pick up different wording. No THANKS this time (2.5.0
  already thanked both contributors; 2.5.1 had none). B1170 (test bots' vpads hidden from Steam) is dev-only, so it
  gets no line.
- Runs: runs 1 and 2 stopped in the full comparison step because rustc crashed (ICE: a missing LTO bitcode file in
  target/debug/incremental, a broken incremental cache, not a test failure). Run 3 with CARGO_INCREMENTAL=0 passed the
  full comparison against the original (401 tests) and committed "Dev stats for v2.5.2" (6c2e829e). Then the run was
  stopped during the platform builds because the desktop was nearly out of memory (other agents' builds). Its
  leftover aarch64 build container was stopped.
- The parked commits are history. Earlier, the three commits (version bump, screenshots, dev stats) were parked on
  wip/V14-2 and reverted on task/V14, so main would not call itself 2.5.2 before the release existed. The parked
  commits were restored by reverting the parking commit, dea0d851 "V14 Restore the 2.5.2 version bump, screenshots and
  stats for the release".
- Run 4 (log: context/v14/run4/log.txt) ran with CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4 and
  HST_RELEASE_NOTES=context/v14/notes2.md. The full comparison against the original passed. All platform builds
  finished. SHA256SUMS was signed. "Dev stats for v2.5.2" was committed again (73d3fb13). Then v2.5.2 was published on
  GitHub and is now Latest: https://github.com/FIZL0/opentennis/releases/tag/v2.5.2. It has all 16 assets: Windows
  zip and exe, Mac dmg, Linux x86_64 and aarch64 tarballs, bare binaries and vulkan tarballs, PortMaster zip, iOS ipa,
  Android apk, AltStore source, web.tar.gz, and SHA256SUMS with its .sig. The AltStore source update ran on
  FIZL0/apps. release.sh pushed the branch itself as part of publishing.

## Not verified / not 1:1

none (release only; no gameplay change). The screenshots are our own menus, not compared with the original (the front
end does not have to match it). The published downloads were not installed and played on each device in this run.

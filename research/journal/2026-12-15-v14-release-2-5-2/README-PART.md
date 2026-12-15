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
  character select, Local chip, graphics settings help). None names a mod or the human-like CPU. Saved as
  context/v14/notes.md and passed with HST_RELEASE_NOTES so a rerun cannot pick up different wording. No THANKS this
  time (2.5.0 already thanked both contributors; 2.5.1 had none).
- Runs: runs 1 and 2 stopped in the full comparison step because rustc crashed (ICE: a missing LTO bitcode file in
  target/debug/incremental, a broken incremental cache, not a test failure). Run 3 with CARGO_INCREMENTAL=0 passed the
  full comparison against the original (401 tests) and committed "Dev stats for v2.5.2" (6c2e829e). Then the run was
  stopped during the platform builds because the desktop was nearly out of memory (other agents' builds). Its
  leftover aarch64 build container was stopped.
- Nothing was pushed, tagged or published: v2.5.1 is still Latest. The three commits (version bump, screenshots, dev stats) are parked on wip/V14-2 and reverted on task/V14, so main does not call itself 2.5.2 before the release exists. Next time: cherry-pick wip/V14-2 (or its first two commits), then run the command below.
- To finish: from this worktree, with enough free memory, run
  `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4 HST_RELEASE_NOTES=/home/ryha/repos/opentennis/context/v14/notes.md env -u HST_BG -u HST_PCSX2 tools/release.sh 2.5.2 publish`.
  The version commit is already there, so it goes straight to tests and builds.

## Not verified / not 1:1

none (release only; no gameplay change). The screenshots are our own menus, not compared with the original (the front
end does not have to match it).

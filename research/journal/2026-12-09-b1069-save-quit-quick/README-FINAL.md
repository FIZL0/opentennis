# B1069: Save and Quit leaves a long black screen (2026-12-09)

User report: after Save and Quit, the game sat on a long black screen before the menu came back.

## What took the time (before)

Desktop, RX 9070, the user's 81 mod characters.

- Save and Quit wrote the save (a few ms) and showed a "Match saved" box.
- Its OK started a 1 s fade to black (60 ticks).
- Then the switch to the menu: 0.5 s waiting for a capture of the last frame (already black), a 0.5 s zoom of that black snapshot, teardown.
- Then the menu started under a plain black loading cover: 649 ms (main menu setup 393 ms, read_text 127 ms, start_baker 61 ms).
- OK to menu was about 2.3 s, of which about 1.3 s was bare black. Without mods it was about 0.8 s of black.
- The write itself was never the slow part on desktop (0.2 to 4.4 ms).

## What changed

- The match is captured on the main thread (it needs the game state, 0.4 to 1.5 ms), then written off the main thread on the async pool (`save_game::Writing`). Where there is no pool, such as headless tests, it runs at once.
- No "Match saved" box on success. A 15-tick (0.25 s) fade to black starts at the pick, under an animated "Saving..." (the word plus three dots, lit in turn every 0.2 s, real time). It lives in `hst-play/src/play/saving.rs`, sized in vmin so it keeps its shape at any aspect, centred.
- The match is left only once the fade is through and the write is done. A failed write, or no point to pick up yet, shows the "Not saved" box as before; its OK goes back to the dialog.
- The way back to the menu is a quick switch (`mode::back_covered`): no last-frame capture or zoom, B740's 0.1 s fade. The same indicator shows on the loading screen with the dots continuing, and it goes when the loading screen does.
- Log lines: "save and quit: picked / match captured in / save written in / leaving the match", plus the mode's "started in" and "loading screen down".
- `HST_SAVE_DELAY=<secs>` holds the write that long, to check the indicator over a slow write.

## Timings after (desktop)

- No mods: picked 8.66 s, leaving 8.91 s, menu started 9.25 s, loading screen down 9.27 s. Menu back 0.61 s after the pick.
- 81 mods: picked to menu started 1.19 to 1.31 s; loading screen down 1.43 to 1.55 s. The menu start-up (830 to 950 ms) is what remains, and all of it is under "Saving...".
- `HST_SAVE_DELAY=1.5`: the fade waits under the indicator, frames keep coming, menu down 1.87 s after the pick.

Evidence (git-ignored): `context/b1069/before4` (old binary); `context/b1069/after2`, `after3`, `after5`, `after6` (logs and shots); `context/b1069/saving-16x9.png` and `context/b1069/saving-2x3.png` (the indicator at 16:9 and in a 600x900 portrait window).

## Tests

- `saving_dots_take_turns`, `saving_spawns_words_and_three_dots` (hst-play saving)
- `saving_on_the_cover_goes_with_it` (hst-play saving)
- `save_and_quit_writes_off_thread` (save_game)
- `save_and_quit_leaves_once_written` (hst menu)

## Not verified / not 1:1

- Not timed on a phone or handheld. The user's device for the report is unknown. On a slow device the menu start-up (not the save) is most of what is left, and it is not made faster here.
- The menu's Startup runs in slices. A long slice (main menu setup, 0.4 to 0.8 s with many mods) holds the frame, so the dots stop moving for that long.
- The "Match saved" box with the score is gone on success (only failures show a box). The score line helper went with it.
- The browser build's write still runs between frames (jobs queue), not on another thread. Not tested there.
- Front-end: ours to design, no comparison with the original.

## Closing session (2026-12-09)

The fix landed on main in an earlier session (commit 390b59d7), but that session ended before wrapping up. This journal was restored from the runner's saved wip commit, and the task is closed here.

The merge gate then failed once on `save_and_quit_writes_off_thread` under load. T155 made that test independent of order and timing (commit 3440f807).

Re-checked on current main: hst-play `saving` (3 tests), hst-play `save_and_quit` (1), and hst `save_and_quit` (2) all pass.

Reproduced: yes. The before log `context/b1069/before4/log.txt` shows the menu starting 649 ms after a 1 s fade plus 1 s capture and zoom (about 2.3 s from OK to menu). The after log `context/b1069/after2/log.txt` shows picked at 8.66 s, menu started at 9.25 s, and the loading screen down at 9.27 s (0.61 s).

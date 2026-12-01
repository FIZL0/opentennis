# B797 — lobby emotes only from the focused window online

B795 made the menus' step ignore controller presses online while the window is behind another (`pad_heard`). The
lobby/select emote input (`plate_emote.rs` `input`) read controllers itself before `step`, so an unfocused second
window on the same machine still played (and sent) a controller's L1/R1 or right-stick emote.

Change: `input` asks the same `pad_heard(true, online, focused)`; when it says no, a controller's flick is not
queued. The held state still updates, so a stick held while the window was behind does not fire on focus. The
keyboard's 1–4 are untouched (only the focused window gets keys anyway); emotes heard from other peers still play.

Tests: `tools/check.sh -p hst plate_emote` (6 pass). The rule itself is covered by B795's `pad_heard` test; no new
integration test because `WINDOW_FOCUSED` is a process-wide static and flipping it would race other tests.

## Not verified / not 1:1

- Not tried live with two windows on one machine (unattended run, no second window to drive); the online lobby is
  ours, not the original's, so there is nothing to compare against.

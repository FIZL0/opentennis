# F104: test mode for character makers

Task F104, a tool for mod makers. Code: `crates/hst-play/src/play/mod_test.rs` and the `--mod-test` flag in
`crates/hst/src/main.rs`. Ours, with nothing in the original to compare against.

## What it is

Run a mod match with the flag:

    hst <iso> --mod DIR --play --court N --mod-test

Without `--mod-test` the plugin is not added and nothing changes. Two keys work in a match, and both show in the
bottom key bar.

## Free camera (F6)

- Starts from the current match view, with its own wider lens (0.9 rad vertical FOV). The match camera's long lens
  made flying look like nothing moved.
- Fly with W A S D (or the bound movement keys), Q down, E up, Shift for four times the speed.
- Look by dragging the mouse, or with the arrow keys.
- A pad's left stick flies and its right stick looks.
- Play is paused while it is on.
- F6 again returns to the match camera.

## Test menu (F7)

A panel on the left, titled "MOD TEST k of n (play paused)". Up / Down chooses a line, Enter plays it. The lines are:

1. The 9 morph channels. Each is held at full strength until another line is picked.
2. Every face, by motion number. Each is played once, both the morph weights and the face UV track.
3. The emote and reaction motions of 1P, each played once:
   - hit by the ball, 0x2b
   - won point, 0x2c (emote 3)
   - lost point, 0x2d (emote 4)
   - won game, 0x2e (emote 1)
   - lost game, 0x2f (emote 2)
   - then the team reactions 0x30 and up that the character has

A mod's extra takes of a motion come in turn.

## Key bar

The bar shows both binds, and says "(pauses)" on each. While one of them is up, the bar swaps to that mode's keys
(fly and look keys, or Up / Down and Enter).

## Presentation only

While either mode is up, the fixed timestep is frozen the same way the pause screen freezes it. On open, every
figure's motion and 1P's morph weights are saved. On close they are restored, along with the timestep. Latched shot,
serve and emote presses are cleared, so the sim carries on from where it stopped. The sim reads Motion through
bodyhit, so this matters.

Test mode is off in netplay, during the court intro, and under the pause screen.

## Tests

- `hst-play` `mod_test`: the key bar lines and the motion names. Passes.
- `hst` `mod_test_flag`: `--mod-test` sets the switch. Passes.
- Clippy is clean.

## Screenshots

Kept in `context/`, not in git: `~/repos/opentennis/context/f104/final/`. Starter mod (`opentennis-mods`
`examples/starter`, exported with `tools/makemod.py`), doubles match on court 4.

- `free-camera.png`: free camera close to 1P.
- `menu-channel-joy_mouth.png`: joy_mouth held.
- `menu-face-won-point.png`: won point face playing.
- `menu-emote-lost-point.png`: lost point emote playing, racket raised.
- `face-closeups.png`: crops of neutral, joy_mouth, and two frames of the won-point face. The mouth and eyes change
  visibly.

Earlier tries are in `~/repos/opentennis/context/f104/run2` to `run10`.

## Review

A fresh spec review found four problems, all fixed:

- A latched emote leaked after a stick look.
- Faces did not play their UV track.
- Pad sticks were missing from the key bar.
- Team reactions above 0x2f were missing from the menu.

## Not verified / not 1:1

- Menu moves play no voice lines.
- The pad has no buttons for the F6 and F7 switches. Keyboard only.
- While play is paused, the menu's drawing steps on a fixed 60 Hz real-time clock.
- The camera starts from the current view, not from a set spot.
- The screenshots are from a doubles match only.
- The key bar adds its items beside the match's hints by looking for the "Pause" label. This is fragile. With the hints
  off, the bar fills the legend itself.
- This is our own feature. Nothing in the original to compare against.

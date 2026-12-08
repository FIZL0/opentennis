# B1014: instant replay cameras, still shot and close-ups

## Summary

After B996, a user on iPhone (build f764a23) saw instant replay cameras that did not match the original, the static
("still") shot most of all. This entry records what the original's replays do, what changed, and what is still not
1:1. Angles were compared by eye in PCSX2 recordings of the original and screenshots of ours.

The still shot (shot 0x52) now follows the stroke close-ups that the disc marks "hands to still", holds the close-up's
last eye, turns to follow the ball, and eases to the script's framing. Close-ups picked at the hitter's swing lean into
their scripted roll. The low close-ups look up at the player. Shots with no second subject no longer turn toward the
court centre.

## What the original does

Found black-box from PCSX2 recordings and the disc's shot data.

- **Still shot** (shot 0x52, glossary "Still shot"). It follows the stroke close-ups whose shot record has the "hands to
  still" byte set (seen: 0x37, 0x4d). It starts at the hit. Its eye is the close-up's last camera (unrolled), held in
  place, and it turns to follow the ball. Its field of view and roll go in a straight line from the close-up's values
  to the script's (40 degrees, level) by the tick the ball first lands. There is no bounce here, so that is hit + 31
  ticks. The closing or next shot starts at hit + 31 ticks. The original also draws radial speed lines over the still
  shot. We do not port those yet (B1016).
- **Framing ease.** Shots with a record flag (0x52, 0x60) blend their framing dead zones, limits and eases in from
  (4, 1, 1) over the first 90 drawn frames. The clock counts drawn frames, so in slow motion the held frames count too.
- **Close-up roll.** On main every close-up was drawn level. In the original, a close-up picked at the hitter's swing
  leans from level to its scripted roll by the hit (up to 50 degrees). The chained smash shots 0x21 to 0x23 roll
  straight away. Rolled shots: 0x21, 0x22, 0x23, 0x2d, 0x30, 0x31, 0x33, 0x37, 0x38, 0x41, 0x43, 0x45, 0x47.
- **"No frame".** The original's frame 0 has no spot (w = 0). A shot turns to face a "second subject" frame only when
  that frame's w is not 0. Our replay frame table returned a full identity (w = 1) for frame 0. So every close-up with
  no second subject (0x45, 0x47, 0x41, 0x37, 0x3d and others) turned toward the court centre. 0x45 sat on the ground
  behind the server, looking down at the court, instead of in front of them looking up. The in-match cut-aways already
  kept w = 0.

## What changed

Code:

- `crates/hst-sim/src/cutaway.rs`: STILL, STILL_FRAME, STILL_TICKS, `Shot::hands_to_still`, `blend_from`, `roll_in`,
  `held_frames`, and the framing ease flag.
- `crates/hst-play/src/play/replay_camera.rs`: still shot hand-over at the hit; eye held from frame 0x70; landing tick
  recorded per hit; roll-in at the pick; slow-motion held frames; frame 0 with w 0; view drawn rolled.
- `crates/hst-play/src/play/instant_replay.rs`: `HST_REPLAY_EVERY=1` env replays every point. A capture aid used for
  the screenshots, not a player setting.

## Tests (before / after)

Each of these fails on main's code and passes now.

- `hst-play` `feel::a_close_up_hands_over_to_the_still_shot`: bot matches with forced replays. A hands-to-still close-up
  must be followed by the still shot with the same eye and FOV, tilted, for 31 ticks.
  - Before: "close-up 0x37 cut to 0x56 at tick 529".
  - After: "close-up 0x37 → still shot for 31 ticks at tick 514", and "0x4d … at tick 674".
- `hst-play` `feel::the_low_close_ups_look_up_at_the_player`: 0x45 and 0x47 must look toward and up at the player.
  - Before: "shot 0x45 tick 797: eye [2.43, -0.01, 10.41] looks [-0.26, 0.48, -0.84], player at [2.43, 0, 11.71]"
    (looking down, away from the player).
  - After: passes.
- `hst-sim` `tests/replay_camera.rs` `replay_close_ups_roll_as_the_games`: on the original's recorded frames, close-up
  roll is within 0.00 to 0.09 degrees of the game's (median). The still shot starts within 0.14 degrees and levels out.
  Drawing level (main) fails, with 0x45 10.6 degrees off.

## Pairs per angle

Pairs are git-ignored, in `context/b1014/pairs/`, original on the left and ours on the right:

s06, s30, s33, s38, s45, s52, s53, s54, s55, s56, s58, s5a (.png)

- The original's frames: `context/b1014/orig1/r{replay}_v{vsync}_s{shot}.png`. 44 shots, including 06, 1d to 23,
  26, 2b, 30, 33, 37, 38, 41, 45, 47, 52 to 56, 58, 5a, 5f, 60 to 63, 66, 68.
- Ours: `context/b1014/ours2/t{seconds}.png` with `log.txt` (stage 1, one shot every 0.5 s).

## Capture method

- The original: our own PCSX2 copy, from the slot-5 save on the ruins court. A script (`context/b1014/orig.py`) steps
  frames and screenshots each new replay shot, up to 3 times.
- Ours: `HST_REPLAY_EVERY=1` with `--stage 1`.

## Not verified / not 1:1

- The pairs are not the same point or court. The original is on the ruins court from the slot-5 save; ours is on
  stage 1. They compare angle and phase by eye only, not the same moment.
- Ours were shot before the frame-0 fix, so the s45 pair still shows the old wrong 0x45 (on the ground, looking down).
  The fix is proven by the test, not by a new screenshot.
- Radial speed lines on the still shot are not drawn (follow-up B1016).
- The still shot's turn to follow the ball can be a few ticks off the original's. The framing ease is counted in drawn
  frames and was approximated from slow-motion speed.
- With no bounce after the hit, the still shot's blend ending at hit + 31 is an assumption.
- Close-up eye offsets on the original's own frames (pre-existing, cause unknown): 0x37 about 0.9 m, 0x3d about 1.0 m,
  0x41 about 1.3 m, 0x3e and 0x43 about 0.4 m, 0x45 and 0x47 about 0.3 m, 0x4d about 0.4 m (medians); the others are
  0.00 to 0.29 m (follow-up B1015).
- Serve, tracking, bounce/closing and cut-away shots were checked in the pairs by angle only. No change was made to
  them.

## Follow-ups

- B1015: close-up eye offsets.
- B1016: still shot radial speed lines.

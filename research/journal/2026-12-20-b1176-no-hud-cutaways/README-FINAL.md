# B1176: --no-hud still showed the replay chip and head balloons

Task B1176: with `--no-hud`, cutaways after a point still showed the "Space Replay" chip and a round balloon over a
head. Seen while making the pictures for B1175.

## Cause

- Replay chip: `instant_replay/hints.rs`'s `draw()` sets its root nodes' visibility every frame in PostUpdate, with
  no order against `no_hud.rs`'s `hide()`. When it ran after `hide()`, the chip came back. The same missing order
  applied to `camera_hint.rs`, and to `legend.rs`, whose order was only right by luck.
- Round balloon: not the timing balloon (`BalloonView`, which `hide()` did cover) but `surprise.rs`'s pop-ups
  (component `View`: "!", sweat drop, "...", swirl, skull). `hide()` never listed them. In doubles, a lost point puts
  "..." over the partner and a sweat drop over the player who erred, through the cutaway.
- The COM/1P..4P tags also showed on the same before frames. They are `name_tags.rs`'s `Tag`, which replaced
  `markers.rs`'s `Marker`; `hide()` only knew `Marker`.

## What changed

- `crates/hst-play/src/play/no_hud.rs`: `hide()` is ordered after `hints::Drawn`, the new `camera_hint::Drawn` and
  `legend::draw`. The `no_hud::Heads` query filter now also includes `surprise::View` and `name_tags::Tag`.
- Drawing only. The sim is untouched.

## Repro and tests

Reproduced on main's code (before the fix):

- `no_hud::tests::hides_after_the_hints_are_drawn` fails: left `[false, false, true]`, right `[true, true, true]`
  (replay chips, camera hint, key legend). It tries both plugin orders, since with one order the schedule can come
  out right by luck.
- `surprise::tests::no_hud_covers_the_pop_ups` fails on main's code too.
- `name_tags::tests::no_hud_covers_the_head_tags` was written together with its fix, so it was not run failing. The
  before frames are its proof.

Captures on main's build: all-CPU match, `HST_WEATHER=0`, one `HST_KEYS` shot per second from 14 s to 140 s,
`--no-hud --play --pads -,-,-,-`.

- Singles: chip at 41, 42, 73, 74, 95-98, 129, 130 s; "!" at 31, 115, 127 s; COM tags between points.
- Doubles: chip plus "..." and sweat balloons in the cutaway at 30 and 31 s; "..." and sweat also at 29 s.

After the fix, same captures, singles and doubles, 127 frames each, looked at as contact sheets: no chip, balloon or
tag in any frame. The doubles frames at 30 and 31 s, checked second by second, show the same play as before, and
the cutaway is clean.

Checks: `tools/check.sh -p hst-play no_hud`: 4 passed. Filters `surprise` 2, `name_tags` 12, `camera_hint` 5 and
`hints` 13 passed.

Captures: `context/b1176/run1` (before, after, before-doubles, after-doubles, and `*.jpg` sheets). Script:
`context/b1176/cap.sh`. Both are git-ignored.

## Why B1085's check missed it

The task line links B1085. B1085 fixed the net being drawn in front of replay shots (`net_hide.rs`). Its check was a
unit test of the net rule plus a shot by the net. It never ran with `--no-hud`, so it could not see this. This is a
different bug; B1085 did not regress.

## Not verified / not 1:1

- `--no-hud` is ours. The original has nothing to compare it with.
- The "THUP" word bubble at the ball when it hits the net is a ball effect, not HUD, so it stays. After-fix frames:
  singles 106 s, doubles 88 s.
- The phone touch pad (`touch_pad.rs`) was not checked with the HUD off.
- The captures are on court 0, which draws no court in `--shot` runs (known, see B1085's journal).

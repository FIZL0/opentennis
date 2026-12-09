# B980 Phone home screen with a controller lays out like desktop

## Bug

User screenshot 2026-12-07, iPhone in landscape, one controller connected. On the phone apps the Clubhouse home's
tiles sat lower than on desktop, and each tile's tagline was cut to one line ending in "…", even with a controller
in hand.

Reproduced: yes.

## Cause

The Clubhouse laid out round the on-screen touch pad whenever the build is a touch build. The menus' reach always
carries the touch pad's shoulder-row box and face-button edge on iOS and Android, even when a real controller had
hidden the touch pad. The room under the shoulder row pushed the tiles about 52 units down and flattened them
(53.5 units tall instead of 60 at the phone's Auto Menu Size of about 113%). That leaves room for one tagline line
instead of two. The pads/disc header also kept out of the hidden face buttons' corner.

## Fix

The Clubhouse lays out round the touch pad only while the touch pad is on screen, that is, while its gamepad is
connected. The menu already tracks that for the takeover prompt. Otherwise it uses the whole view, as desktop does:
tiles at the desktop height, two tagline lines, header in the bottom-right corner. Touch-only play is laid out
exactly as before.

- New functions `touch_laid`, `home_view` and `room` in `clubhouse/layout.rs`.
- Header in `clubhouse/bar.rs` gated the same way.
- Test: `clubhouse/tests_pad_home.rs`, `a_controller_gets_the_desktop_home_on_a_phone`. On phone grids on their side
  and held up (844x390 with notch insets, 800x360, 390x844) at Menu Size 100%, 113% and 130%: with no touch pad, the
  tiles equal desktop's on that view. By touch, they go under the shoulder row. Every part stays in view and clear of
  the others.
- `tools/check.sh -p hst clubhouse`: 52 tests passed.

## Shots

Before and after shots are in `context/b980/` (scratch, not in git). All at 844x390 with `HST_TOUCH=1`,
`HST_SAFE=47,0,47,21`, `HST_MENU=main`.

- `before-touch.png`: tiles under the pad's row, one-line taglines.
- `before-desktop.png`: desktop reference.
- `after-pad.png`: touch build with the touch pad hidden as a controller hides it. Desktop layout, two-line taglines,
  header in the corner.
- `after-touch.png`: identical to `before-touch.png`.

`--shot` reads no gamepads, so for `after-pad.png` the pad was hidden with a temporary local env switch in
`touch_pad.rs`. That switch was reverted before committing and is not in git.

## Not verified / not 1:1

- Not tried on a real iPhone or Android with a real controller. The controller case was shown with the touch pad
  hidden by the temporary switch, since `--shot` runs read no gamepads.
- The Online toggle's L1 badge is missing in `after-pad.png`, because no real controller was connected in that shot.
  The badge is hidden while no non-touch pad is connected. With a real controller it shows. Not seen in a shot.
- Menu Size Auto stays the phone's (about 113%) with a controller, so the tiles are a little bigger than desktop's
  100% on the same window. The brief asked for the layout, not the size. This is front-end, so no 1:1 with the
  original applies.

## Decision: touch still seated beside a controller

When the on-screen pad holds 1P and a controller joins as the next player, the on-screen pad stays drawn, so the home
keeps the touch layout. Once the controller takes 1P (the takeover prompt's Yes), the pad hides and the home switches
to the desktop layout. The test drives the controller side through the real switch. It drives the touch side only
through the layout with the pad up, because the "pad connected" state belongs to the takeover module, which this task
doesn't own.

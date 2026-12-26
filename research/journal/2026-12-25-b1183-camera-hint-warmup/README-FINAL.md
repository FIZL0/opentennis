# B1183 — the "Change camera" hint chip warmed for every device under the loading screen

## Bug
A match started on touch (phone or tablet) and then played with a controller or the keyboard made the "Change camera"
hint chip's picture mid-match, while the hint was flashing at the start of live play. That is a mid-match load.

The loading-screen warm-up (B1093) only made the chip for the device last used, and not at all when that device was
touch. The cache also held one chip only, so a later switch between devices made another one.

## Reproduced
New test `play::camera_hint::tests::touch_start_warms_the_controller_chip` (crates/hst-play/src/play/camera_hint.rs).
It builds a world with the last device = touch, one controller connected and the loading screen up, runs the hint's
draw, takes the loading screen away, switches to the controller with the hint flashing, and runs draw again. It asserts
that no new picture was made. It checks both the pad and the keys case.

- On main's code it fails: `assertion left == right failed: pad: a chip made mid-match`.
- With the fix it passes: `tools/check.sh -p hst-play camera_hint` gives TESTS PASSED, 6 tests.

## Fix
Under the loading screen the hint now makes the chips for the device in use, the keyboard, and each connected
controller. It never makes the touch one, since touch shows no hint. It keeps every chip it made (one per look), as
the instant replay's hints already do (B1093a).

## Not verified / not 1:1
- Not checked on a phone or the iOS Simulator with a real controller connected. The unit test drives the hint's draw
  system directly.
- A controller connected only after the loading screen still makes its chip when first used mid-match. Nothing can
  know its maker's button style before it connects.
- Presentation only. The original has no such hint, so there is nothing to compare against.

# B873: Save Bug Report on iOS opens the share sheet

## What landed

On iOS, Settings → Gameplay → Save Bug Report now saves the zip (as T35 did, into Documents) and then opens the
system share sheet with it, so the player can send it by Mail, Messages, AirDrop or Save to Files straight away.

- Rust: `crates/hst-base/src/ios.rs` has `share(file)`. It dispatches to the main queue and presents a
  UIActivityViewController with the file's URL, from the view controller in front (the key window's root view
  controller, then whatever it presents on top).
- On iPad the sheet is a popover, and UIKit throws unless it has an anchor. The anchor is the middle of the game's
  view, with no arrow.
- `options.rs` `save_bug_report` calls `share(file)` after a successful save. The side panel note adds "(the share
  sheet opened with it)", the same as on Android (B874, same session).

## Checked

- `tools/ios-build.sh check -p hst --features ship` passes (cross-check for aarch64-apple-ios from Linux).

## Not verified / not 1:1

- Not run on an iPhone or iPad. The build machine has no Mac, simulator or iOS device. Whether the sheet shows, the
  iPad popover anchor, and that Mail or Save to Files receive the zip all need a person on a device. Added to
  `plan/HUMAN.md`.
- The original game has no bug report, and menus are ours to design (PLAN.md), so there is nothing to compare
  against.

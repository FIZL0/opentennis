# B1005: Landscape only on iPhone/iPad

The iOS app still turned to portrait. Since B1004 the touch pad is laid out for a phone on its side only, so an upright
phone got a cramped, wrong pad. This task makes the game landscape only on iPhone and iPad, and drops the browser pad's
upright layout to match.

## Cause

- `tools/ios-ipa.sh` (the Info.plist heredoc) listed Portrait and PortraitUpsideDown in `UISupportedInterfaceOrientations`
  (and the `~ipad` key), so iOS allowed upright.
- `crates/hst-base/src/ios.rs`, the `orientation` system, had a `Hold::Portrait` state that followed the device into
  portrait (from M144 / B694) and mapped it to `ValidOrientations::Portrait`.
- `web/touch.js` had 4 `@media (orientation: portrait)` rules from B112, B312, B313 and B531 that laid the pad out upright.

## Reproduction (before)

Rendering the plist heredoc from `tools/ios-ipa.sh` on main and parsing it with `plistlib`:

- `UISupportedInterfaceOrientations`: LandscapeLeft, LandscapeRight, Portrait
- `UISupportedInterfaceOrientations~ipad`: LandscapeLeft, LandscapeRight, Portrait, PortraitUpsideDown

Also on main: `ios.rs` had `Hold::Portrait` mapped to `ValidOrientations::Portrait`, and `web/touch.js` had the 4 portrait
rules. Captures: `context/b1005/before.txt` (the ios.rs and touch.js grep) and `context/b1005/plist.txt` (the plist keys).

## Fix

- Info.plist lists only LandscapeLeft and LandscapeRight, for both keys. `UIRequiresFullScreen` was already true, which
  iPad needs for an app that doesn't allow all orientations.
- `ios.rs`: the hold is now `Landscape` (either side; iOS turns between the two sides with the device) or `Locked`
  (the B694 rotation lock: `LandscapeRight`, camera and Dynamic Island on the left). There is no portrait hold. The only
  way back from `Locked` is a landscape report that the accelerometer agrees with (the lock is off). The doc comment
  says why: an iPhone's rotation lock makes UIDevice report portrait however the phone is held, and an iPad's lock holds
  the current side itself.
- `web/touch.js`: the 4 portrait media rules and their comments are removed. The chat, shoulder and Select/Start
  positions are the landscape ones.

The code is in commit `4859a6f1` on `task/B1005`. This session did not commit.

## Verification

- Plist check, after: the same heredoc, parsed with `plistlib`, lists only LandscapeLeft and LandscapeRight for both
  `UISupportedInterfaceOrientations` and `UISupportedInterfaceOrientations~ipad`.
- `tools/ios-build.sh check -p hst-base` (aarch64-apple-ios) finished clean. The build was cached, so it was a no-op
  compile in this session.
- `node --check web/touch.js` passes.

## Not verified / not 1:1

- Not tried on a real iPhone or iPad. An unattended run has no device, so these are unchecked:
  - that the game stays on its side when the phone is turned upright;
  - that rotation lock still holds LandscapeRight.
- Menus and UI don't have to match the original (rule: menus are ours to design), so no 1:1 check applies.
- `web/manifest.webmanifest` still says `"orientation": "any"`. It is not in this task's files, so it is filed as a
  follow-up (see below).
- No full IPA was built; a release build takes too long for this check. The plist was rendered from the script's heredoc
  instead.

## Follow-up

- Installed web app (home screen): `web/manifest.webmanifest` should be landscape to match the pad. Filed as a plan task
  with `agent-runner plan add B ... --after B1005`.

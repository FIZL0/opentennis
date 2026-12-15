# F122 Account pop-up: copy code, import/paste code on every device

Builds option A of concept K28: the Account pop-up gets a Copy button, an Import code path that reads the clipboard
on every device (iOS and Android included), a red Remove account pop-up, and a hint for people without an account.

## What it does now

- `crates/hst/src/play/main_menu/clubhouse/account.rs` is rewritten. The pop-up is called "Account".
- No account: two lines. You keep your name, progress, stats and leaderboard ID; no email or password, just a code.
  Rows: Make an account, Import code.
- With an account: the code sits in a cream card with a Copy button, then "Leaderboard ID: #TAG". Rows: Copy code,
  Import code, Remove account (red). Copy shows "Copied" under the pop-up for about 1.5 s.
- Import code reads the clipboard. A code there opens an Import code pop-up (the code in a field, "Pasted from your
  clipboard.", and Use / Type it). No code there opens the code keys, whose wide key now says Paste.
- Remove account opens a red "Remove account?" pop-up: the warning, the code card with Copy, then Keep it (the
  focused choice) and Remove. The ○ button steps back one pop-up at a time.
- `crates/hst/src/play/main_menu/profile.rs`: the Account row reads "Account: make one >" or "Account: #TAG >". With no
  account, a gold ribbon "Make an account to save your progress on any install" sits above the rows. The box grows
  upward, so the rows don't move and taps land where aimed. The name chip gets a red dot.

## Clipboard per platform

- Desktop and Steam Deck: Bevy's clipboard.
- Browser: Copy uses the page's existing copy card on touch screens (Safari only writes inside a tap), otherwise the
  clipboard. Import reads a Ctrl+V on the page, or asks the page to read the clipboard. The answer comes a frame later.
  iOS Safari may ask for one more tap, and the pop-up says so.
- iOS: new `hst_base::ios::clip_set` / `clip_get` (UIPasteboard).
- Android: new `hst_base::android::clip_set` / `clip_get` (ClipboardManager over JNI).
- A small system in account.rs (`clip`, registered with one line in `main_menu.rs`) does the clipboard work before the
  menu step, so the browser's answer goes to the pop-up and not to Join by Code.

## Screenshots and states

A temporary `--shot` hook (removed before landing: not asked for) opened each state, with a made-up code in a scratch
`HST_DATA` folder. Screenshots are in `context/f122/` (git-ignored). At 16:9 and a tall phone shape they look like the
concept's mock-ups.

## Tests

- `tests_account.rs`, three tests: make, copy and import; import with nothing on the clipboard (including the keys'
  Paste and a refused code); the Remove pop-up.
- `tests_profile.rs`: rows stay put with and without the ribbon; the card's Copy button takes taps.
- The tests share a lock because the account is process-wide.

Checked: `hst` tests pass. Type-checks pass for the browser (`tools/webcheck.sh`), iOS (`tools/ios-build.sh check`)
and Android (`cargo check` with the NDK).

## Not verified / not 1:1

- iOS and Android clipboard calls were only build-checked, not run on a phone. No device run in an unattended slot.
- The browser paste path (page reading the clipboard, iOS Safari's extra tap) was not driven in a browser here. It was
  reasoned from the Join by Code paste path it reuses.
- iOS 16+ shows its own "Allow Paste" prompt when Import code reads the clipboard; whether the frame waits on it was
  not seen on a device.
- The code card has a solid brown ring, not the mock-up's dashed one. The code is not in a monospace font, since the
  menus use one font.
- The front-end doesn't have to match the original game (PLAN.md), so there is nothing to compare against the original.

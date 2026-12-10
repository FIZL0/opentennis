# B1088: player names on phones

## Task

On a phone the match's player names were too small. Two places: the 1P/COM tags drawn over the players, and the
names on the score portraits.

Asked: bigger on phones, scaling with the physical screen size, still pinned, not covering the score or the touch
buttons. With no phone, the HUD stays as it is now.

## Reproduced

On the branch's base code, `HST_TOUCH=1 --shot` at 2622x1206 with `HST_WINDOW='2622 1206 3'`, so the logical view is
874x402 like an iPhone at 3x.

- The head tags came out about 40 px tall on a 1206-px-high screen, roughly 2-3 mm on a 6" phone.
- The portrait's small seat tag is drawn at 0.7 of a tag.

Shots are in `context/b1088/run1/` (before-phone.png, before.png, after2-phone.png, after2-doubles.png,
plates-cmp2.png, doubles-cmp.png). They are not in git.

## Fix

- New module `crates/hst-play/src/play/name_tags/phone.rs`. Factor = 640 / the view's logical height, clamped to
  1.0..1.8. It applies only when the game is played by touch (iPhone/Android app, `HST_TOUCH`, or a page last played
  by touch). Otherwise it is 1.0.
- Phones have about 1/160 in per logical px, so the factor follows physical size. A phone held sideways (about
  390-430 px) gets roughly 1.5-1.65x, a 402-px iPhone 1.59x, and tablets (768 px and up) 1.0.
- `name_tags.rs`:
  - Head tags: the quad is scaled by the factor and grows up from its anchor over the player.
  - Score panel and boards (not the result screen): the pill's small seat tag grows from 0.7 to up to 0.9 of a tag.
  - Pill name line height cap goes from 17 to 17 * factor. The pill's box still bounds it.

## Check

- Same shots as above. Tags over the players are about 1.6x.
- "1P" and "Ana" on the portrait are bigger, clear of the score digit and of the "A Team" ribbon in doubles.
- Tests: `phone::tests::phone_names_grow`, and the SmallTag placement test extended for a phone factor.
  `tools/check.sh -p hst-play name_tags`: passed.

## Not verified / not 1:1

- Not run on a real phone. A desktop shot with a forced 3x scale factor stands in.
- The game and set boards' portraits on phones were not shot. They use the same code path as the score panel.
- A far player's bigger head tag near the top of the screen can briefly overlap the Sets/Games bar. Head tags are 3D
  quads, not pinned HUD.
- This is our addition, not in the original. It is presentation layered on top, with no sim effect.
- An unnamed player's portrait label (e.g. "COM" over "Lv 5") is not enlarged: it already fills its cell, and growing it would run into the rank under it and the face. Only a named player's small seat tag and name grow.
- B1079 (the menus' phone default) is not on this branch, so the curve here (640 / logical height, up to 1.8×) is its own, not shared with the menus' (`PHONE_SCREEN` 440, up to 1.3×); names needed to grow more than the menus to be readable.

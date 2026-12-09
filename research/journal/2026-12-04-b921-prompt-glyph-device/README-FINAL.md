# B921: button prompt icons follow the device in use (2026-12-04)

Online lobby and select: the Mode / Swap team pill drew keyboard keys while the player was on a controller.

## Cause
The pill's button art came from the *seated* device (seat 1P's, or the guest's first seat), not the device in use.
A mouse click or tap counts as the keyboard, so entering Online by clicking seats the keyboard. The lobby takes
presses from any device, so a pad then works the lobby while the pill still shows keyboard keys.

## Reproduced before the fix
A scratch test rendered the hosting lobby with the keyboard seated and a PlayStation pad as the last-pressed device.
The Mode pill glyph came out as (Keys, 3) instead of (Ps, 3). Output: `context/b921/before.txt` (git-ignored).
The same test after the fix passes: `context/b921/after.txt`.

## Fix
- The new `frame::page_glyph_in` draws in the art of the device that last pressed (`legend::last_style`, the same source the
  legend uses). It is still shown only when the seat it checks has a pad or the keyboard.
- The top bar's choice moved to `lobby::mode_glyph(m, last)` so the test can pass an explicit style.
- Glyph numbers were already right: lobby △ (`LOBBY_MODE_GLYPH` 3), select □ (`MODE_GLYPH` 4). The wrong part was
  the style, not the glyph.
- The host lobby's Remove/Kick hint (`card_remove::hint`) had the same mismatch, since the lobby takes any device. It
  now follows the last-pressed device too.
- `frame::page_glyph` itself keeps the seated device: its other caller, the local Ready bar (`confirm.rs`), is
  worked by 1P's device only (spec review caught the first version changing it too).

## Left as is, on purpose
- Each roster card's own "Swap teams" / "Leave" pill (`roster.rs`, `roster/draw.rs`) shows that card's seated device,
  because only that device can press it.
- The local select's Singles/Doubles pill and the add-computer card use 1P's (lead) device, because only 1P's device
  works them there.

## Test
`online/tests.rs` `mode_pill_art_follows_the_device_that_last_pressed`: host and guest, lobby and select, keyboard or
pad seated, last pressed Keys / Ps / Xbox. The art is the last device's; the glyph is △ in the lobby and □ on select.
`tools/check.sh -p hst main_menu`: 649 passed.

## Not verified / not 1:1
- No screenshots of the lobby or select with a pad versus the keyboard. `--shot` runs read no pad, and `HST_LEGEND`
  forces one style for every prompt, so a shot cannot show a device switch. The render-level repro test stands in
  for the shots.
- Before any press `last_style` would be its first style, but the legend's fill sets it every frame before menus draw, so
  this is not seen; not covered by a test.
- Menus are ours, not 1:1 with the original, so there is no comparison against the original.

reproduced: yes

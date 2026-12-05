# B924: Phone main menu with Safe Area on (cut off, doubled buttons)

## Bug

Seen in a user screenshot from an iPhone after F80 (Safe Area goes up to 12.5%, 15% and 20%):

- Grey bars left, right and bottom around the Clubhouse (main menu) backdrop.
- The touch pad's top buttons (Online on/off, Settings…) sat over the menu's own Online toggle and the
  Settings / Donate / Quit pills, so the labels showed twice.
- The pads, disc and version text sat under the ✕ button.

## Reproduced

Before the fix, on main's binary: `context/b924/shots.sh OUT BIN` takes Clubhouse `--shot`s at 874×402 (an iPhone 16 Pro
on its side) with `HST_SAFE=62,0,62,21`, `HST_TOUCH=1`, `HST_MENU=main`, and `settings.txt` safe_area = auto / 10% / 20%
in a scratch HST_DATA.

- Before: `context/b924/before/club-{auto,10,20}.png`. All three show the bug: grey strips (Auto: the device's safe
  area; 10% and 20%: the whole margin), the touch top row overlapping the menu pills at every setting, and at 10% and
  20% the touch pad stayed at the window edges while the menu moved in. The header sat under ✕.
- After: `context/b924/after/`. Pair image `context/b924/side-by-side.png` (before left, after right).
- Portrait checks: `context/b924/after/port-{auto,20}.png` (402×874, `HST_SAFE=0,62,0,34`) and `context/b924/port-pair.png`.

## Causes

- The Clubhouse backdrop was drawn only inside the menus' view. The HUD camera draws only the view, and the render's
  wall bleed (B623) took only Span-anchored quads, not the Clubhouse's centred sky and photo.
- The touch pad laid out from the device's safe area only (`widescreen::safe_insets`), never from the Safe Area
  setting's margin, and kept its full-window size.
- Nothing in the Clubhouse kept clear of the touch pad's shoulder row or face buttons.

## Fix

- `widescreen::safe_insets` now includes the Safe Area margin. At None it is still the device's insets, since a button
  under the notch can't be pressed.
- New `widescreen::pad_scale()` shrinks the pad by the margin: the room inside the margin over the room inside the
  device's insets, taking the narrower way. It is 1 at Auto and None, so the default phone pad is unchanged. The touch
  pad `Layout` multiplies its unit by it.
- New public helpers `touch_pad::face_left` (the face buttons' left edge) and `touch_pad::row_box` (the shoulder row's box).
- New module `crates/hst/src/play/main_menu/safe_reach.rs`:
  - `Reach`, held in `Grid` and set by `fit_grid`, holds the window's edges, the touch row's bottom (on its side) or top
    (upright), and the face buttons' left edge. All are in the menus' 640×448 units. Those units are not square: 640 across
    the 4:3 screen's width, 448 down its height.
  - `Menu::club_view` is the Clubhouse's room below the touch row.
  - `past_view` marks a quad that spans the view one way and reaches past it, so `render.rs` gives it the B623 `Bleed`
    copy onto the whole window.
- Clubhouse: the backdrop is drawn out to the window's edges. The toggle, pills and tiles are laid out in `club_view`.
  The header (pads, disc, version) ends left of the face buttons on a landscape touch screen, and sits above the pad's
  shoulder row when upright.
- Web: `web.rs` `touch_insets` sends the same insets and scale to `web/touch.js` (`hstTouchInsets`). Its CSS now uses
  max(env(safe-area-inset-*), the margin) and scales `--u`. Type-checked with `tools/webcheck.sh`; not run in a browser.

## Tests

- `widescreen::touch_pad_insets_follow_the_safe_area_setting`
- `safe_reach::tests::{window_and_pad_in_menu_units, past_the_view}`
- `tools/check.sh -p hst main_menu` (658 pass), `-p hst-play touch_pad`, `-p hst-base widescreen`: all pass.

## Not verified / not 1:1

- Original game: none. Safe Area, the touch pad and the Clubhouse are our own additions (front-end, not 1:1 per PLAN).
- No real phone: insets were faked with `HST_SAFE` on desktop `--shot`s. The iOS and Android apps were not built or run.
- Web pad (`touch.js`): changes are only type-checked (webcheck), never seen in a browser.
- Only the Clubhouse was fixed for the touch row and backdrop. Other menu screens and the in-match HUD at a margin were
  not checked. The match score panel already drops below the shoulder row via `top_row`, which now follows the margin too.
- The key-hint strip's dark band reaching to the window bottom at a margin (seen in F80) is unchanged.
- At 20% on a phone, everything (menu and pad) is small. That is what the margin asks for.

## Spec review

- Fixed: the bleed rule (`past_view`) first took any quad spanning the view one way and poking past an edge, so a
  full-height panel sliding in on another screen could have been copied into the margin. It now needs the quad to
  cover the whole window one way (as the Clubhouse backdrop does after `out_to_window`) and is off without a window.
  Re-shot: `context/b924/after2/`, `context/b924/after2.png`, backdrop still full screen at Auto, 20% and upright.
- Kept, differs from the brief's words: the brief asks that the touch overlay's buttons "sit exactly on the menu's".
  The two rows don't match one for one (the pad has L1 / Select / Start / R1, the menu has the Online toggle and
  Settings / Donate / Quit), so stacking them would hide Donate and Quit under pad buttons that do something else.
  The Clubhouse's toggle and pills go just under the pad's row instead: nothing shows twice and every button works.
- Kept, not asked in so many words: the pad shrinks with the margin (`pad_scale`), since at 20% a full-size pad covers
  the shrunken menu; and the margin also moves the pad in matches, since the pad is one overlay with one inset.
- Checked, not a bug: the web send sits after `follow_safe_area`'s early return on no insets, but our page always
  has `hstSafeArea` (zeros with no notch), so it returns only where there's no `touch.js` either. The send is
  checked every 30 frames, so the web pad can take up to half a second to follow a settings change.
- Files outside the line: `crates/hst-play/src/play/touch_pad.rs` (the native pad) and `web/touch.js` (the web pad);
  `android.rs` and `ios.rs` needed no change (they only report the device's insets).

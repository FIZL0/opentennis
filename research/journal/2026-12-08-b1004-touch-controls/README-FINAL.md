# B1004 Touch controls rework (from PR 9)

PR 9 (a contributor) brought in as is (commit ced74a1b, co-author kept), then reworked (8d1dd98b and after).

## What it is now

- **Touch Layout: Standard (default) / Classic**, settings key `touch_layout = standard|classic` (the PR's
  `touch_classic` key isn't read). Standard: ✕ Topspin the biggest in the middle of a curve under the right thumb,
  ○ Slice below left, △ Lob above right, □ small above the curve's inner end; Start (Pause) and Select (Camera)
  at the top left, L1/R1 (emotes) at the top right. Classic: the old diamond and row.
- **Landscape only.** `Layout::upright` and every portrait branch are gone from `touch_pad.rs`.
  Android's manifest already says `sensorLandscape` (`tools/apk.sh`). iOS still allows portrait (`tools/ios-ipa.sh`
  plist, `crates/hst-base/src/ios.rs` follows the device), and the web's `touch.js` has portrait rules: B1005.
  The menus' own portrait leftovers (`safe_reach` `pad_top`, `pad_lane`, clubhouse bar): B1006.
- **Scores along the top** whenever the pad shows (`touch_pad::scores_on_top`): the 1P team's side of the panel
  top left (else the near team's), the other top right. `panel::along_top` lays each team out as `halves` does (the
  team at the top, on its side), keeps the top half, on one screen; `Room::place` is main's again (the PR's
  `stacked` bypass was the same as `vplace_clear` for top-half quads), so the rows drop below the pad's shoulder
  row and pin like widescreen.rs. The PR's Touch-Friendly Scores switch is dropped: with the pad on there is no
  case for the bottom-right panel under the buttons.
- **Fixed Stick** (default Off) kept: in a match the stick keeps its circle (a touch within 1.35× its radius).
- **Edit Touch Layout** from the pause (locked "In match" elsewhere): the pause hides, the four face buttons and
  the stick show with a ring round the selected one, a bar −, +, Reset, Done. Drag moves, −/+ size (75–130 %).
  `Layout::of` pushes the face group back inside the right half under the row and the stick inside the left half,
  safe area kept, and stores the moves that fit (`Layout::custom`), so a drag can't park anything off screen.
  Leaving without Done (pause shut, match on) undoes the moves; Done sets `SAVE_REQUESTED`, and the menus' step
  copies `custom_layout()` into the settings and pushes `Effect::SaveSettings` (no early return, no own write).
  `CustomLayout::DEFAULT` is the one const; saved as `touch_buttons = x, y, scale` / `touch_stick = x, y, scale`.
- `pad_zones` / `top_row` / `face_left` / `row_box` all come from the chosen layout as moved (`Layout::zones`).
- Corner radius and ring colour set only when they change; touch rows in Gameplay only where
  `touch_page()` (= `touch_pad::on()` natively); the cfg guards around `EDITING` are gone (`touch_pad::editing()`
  compiles on wasm; `tools/webcheck.sh` passes).

## Regressions in the PR (reproduced on ced74a1b, fixed)

`tools/check.sh -p hst-play touch_pad` on the PR commit:

- `a_gamepad_the_menus_dont_see_and_a_real_pad_replaces` panicked `assertion failed: just && held` and
  `no_pad_till_the_splash_is_tapped` panicked `assertion failed: cross(&mut app)`: the PR's `drive` returned early
  in menus (`if menu { release; return; }`), so taps on the menus' buttons never pressed, and the B221 corner stick
  form was lost.
- `layout_follows_the_browser` failed: it checks the diamond, no longer the default (now `Layout::of(.., true, ..)`).

After: `tools/check.sh -p hst-play` 385 passed, `tools/check.sh -p hst` 853 passed. New tests:
`both_layouts_keep_their_parts_apart` (both layouts, phone 852×393 with insets and tablet 1024×768: row above the
face buttons and stick, face right half, stick left half, all in the safe area), `moved_too_far_the_pad_stays_on_the_screen`
(offsets ±40 u every way at 130 % on four landscape shapes: everything inside, stored moves lay out the same again),
`score_strip_clears_the_shoulders` for both layouts, `panel::touch_scores_along_the_top`.

The first Standard layout (□ at the curve's far left) failed the lobby's `the_lobby_keeps_clear_of_the_touch_pad`
(lane 567 < 600 menu units at 1280×720 with insets) once `pad_zones` followed the layout: □ moved above the curve, the
group is now no wider than the diamond.

## Shots (context/b1004/)

`before-*` is main's build (no PR), `after-*` this branch, `HST_TOUCH=1`; matches `--play --shot-at 12`, menus
`HST_MENU=main`; phone (19.5:9) `HST_SIZE='852 393' HST_SAFE=59,0,59,21`, tablet (4:3) `HST_SIZE='1024 768'`.

- before-phone-match.png / before-tablet-match.png: 1P's team panel bottom left, B team's top right under nothing
  but its own corner; at the phone's size the bottom-left panel sits beside the stick's area.
- after-phone-match.png / after-tablet-match.png: Standard pad; A Team (1P) top left, B Team top right, both under
  the Pause/Camera and Emote row, scaled the same on both shapes.
- after-phone-menu.png: Standard in a menu: the corner stick, the row's labelled Settings / Online on/off, ✕ Choose,
  ○ Back. after-phone-classic-menu.png: the same with `touch_layout = classic` (the diamond).

## Touch-navigation audit

The touch pad has ✕ ○ □ △ L1 R1 Select Start and the stick; no L2/R2/L3/R3. Menus with a legend label the pad's
buttons with what they do (B662/B952), so anything on those buttons works by touch.

| Screen | Action | Today needs | Proposed touch way |
| --- | --- | --- | --- |
| Character select, online lobby | Settings | R3 / keyboard (no R3 on the pad) | Settings pill in the top bar (B1007) |
| Controllers (assign) | Start/Done, Add COM | Start, △ (pad buttons work; no mouse tap) | pill/tap areas (B1008) |
| Character tiles | Favorite | △ (pad works; no mouse) | B1008 |
| Gauntlet | Page / Select / Card | □ Select △ (pad works) | B1008 |
| Challenge list, tournament standings | Card / Page | △ □ (pad works) | B1008 |
| Continue | Delete | △ (pad works) | B1008 |
| Umpire picker | Hear voice | △ (pad works) | B1008 |
| Replay prompt (match) | chips | □ / buttons (pad works; chips not hit-tested) | B1008 |
| Main menu | ○ back to the splash, emotes | ○, L1/R1 (pad works) | fine as is |

Only Settings from the select/lobby is a true touch gap; the rest are mouse gaps the pad covers. None was cheap
inside this task's files, so all are filed.

## Not verified / not 1:1

- Not run on a real phone or tablet: desktop `--shot`s with `HST_TOUCH=1` / `HST_SAFE` only (no device in an
  unattended run). Dragging in Edit Touch Layout was checked by tests, not by a finger.
- The web build's pad is `web/touch.js` (still the diamond, no Touch Layout rows there); not changed.
- The Standard layout's spacing is the contributor's, with □ moved; not tuned against real thumbs.
- Touch controls are ours, not the original's: nothing here is 1:1 with anything.

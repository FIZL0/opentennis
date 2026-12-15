# F123 Hint viewer in Options

Settings › Gameplay has a new row, "Loading Hints" (value "View"). It sits just before Save Bug Report in every
Gameplay row list. The browser build has no Save Bug Report, so there the row is last. ✕/Enter opens the Hint Viewer,
new module `crates/hst/src/play/main_menu/hints_page.rs`. It shows the disc's 38 hints (MENU/WALL/WALLnn.XB0 →
l_txtNN.tm2), one at a time, on the loading screen's white pane and logo panel. It always opens on hint 1.

The viewer reuses the loading screen's Loading.tm2 pieces and its texture-pack lookup, through new helpers in
`crates/hst/src/loading.rs`: `hint_picture`, `pane_art`, `court_picture`, `pane_nodes`, `screen_node`, `screen_rect`
and `HINT_COUNT`. The cover code itself is unchanged. The background is the disc's court 1 loading picture, which
covers the view at 4:3 and is cropped, never stretched, with black behind it. "n / 38" sits on a dark pill under the
pane, a Back pill is at the bottom left, and chevrons are drawn either side of the pane.

Input:
- Paging wraps around. Keys: the bound Left/Right, arrows, Q/E, PageUp/PageDown. Pad: d-pad, left stick (one page per
  push), L1/R1. A click or tap on the window's left or right half. A touch swipe of more than 6% of the window width
  (right to left goes to the next hint).
- Back: Esc, Backspace, BrowserBack, the bound Cut key, ○/East, a right click, or a tap on the Back pill.
- The menu's own step ignores all presses and pointer acts while the viewer is open (a `viewing` flag in
  `step_sys.rs`, next to Edit Touch Layout's `editing`). The viewer's system runs after the menu step, so the opening
  press doesn't also turn a page, and Back doesn't leave Settings.
- While it is open, the legend strip shows only "Page" and "Back".

Viewing marks nothing as seen: `hints.txt` is never touched. `HST_MENU=hints` or `hints-N` opens the viewer for `--shot`.

## Checks

- Unit tests `hints_page_wraps` (paging wraps 1..38 both ways and reaches every hint once a lap), `hints_page_layout`
  and `hints_page_cover`. The options and legend tests pass.
- `--shot` at 1280×720 (16:9) and 960×720 (4:3), each with the HD pack (`hst_hd`, from a data folder that links only
  that pack) and without it (the ISO symlinked in an empty folder). The hint text is visibly sharper in the HD shots.
  A 540×960 portrait shot scales uniformly.
- Keyed runs: from Settings › Gameplay, Enter opens the viewer on 1/38, D goes to 2/38, and Esc returns to Settings on
  the Loading Hints row. From the viewer, Left on 1 wraps to 38, Right twice gives 2, and Esc closes the viewer without
  leaving the menu under it.
- Screenshots are in `context/f123/` (git-ignored).

## Not verified / not 1:1

1. The viewer is ours, not the original's. The original has no hint viewer, so there is nothing to compare against. The
   pane, logo panel and hint placement are the loading screen's own rects.
2. Swipe and tap on a real phone, and the browser build's touch, were not tried: no device in an unattended run. Only
   keyboard input was driven, plus the unit tests of paging.
3. The court picture covers the HUD's view only. With a fixed Aspect Ratio or a safe area, the strips outside the view
   still show the Settings page's own background.
4. "n / 38" and Back use Bevy's default font, not the menu's bitmap font.

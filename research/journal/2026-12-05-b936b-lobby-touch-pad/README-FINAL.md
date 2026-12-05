# B936b — Online lobby clear of the phone touch pad

## Report

A user screenshot (`context/notes/uploads/20261205-100854-IMG_2762.png`, iPhone on its side with the touch pad on)
showed three collisions. The pad's Start button and its word sat on the header's Public button (it read "PubliStart").
The ✕ "Change Character" word sat on the Start-match button. The Team up popup's top ran into the header row.

Reproduced: yes.

## Reproduction

The test `clear_of_the_touch_pad` (`crates/hst/src/play/main_menu/online/lobby.rs`) lays the lobby out with the touch
pad on, at 874×402 (about 19.5:9) and 1280×720 (16:9), with and without notch or home-bar insets, at Menu Size 100%
and 125%, as host and as guest. It asserts three things. Every top bar button starts below the pad's shoulder row.
Start's right edge is left of the face buttons. A six-row popup (Team up) starts below the header and ends inside the view.

On the unchanged code it failed with:
- `top bar button [504.46, 22.07, 220.0, 18.67] under the shoulder row (to 56)`
- `popup [190.0, 69.0, 260.0, 310.0] into the header (to 77.16)`

After the fix it passes.

## Before and after

Release-build shots with `HST_TOUCH=1` at 874×402 and 1280×720, for `HST_MENU=lobby`, `lobby-kick` and `lobby-gauntlet`.
The Team up menu was opened with `HST_KEYS="4:ArrowUp 4.5:ArrowRight 5:ArrowRight 5.5:ArrowRight 6:Enter"` on the
gauntlet lobby. The images are in `context/b936b/before/` and `context/b936b/after/`. `team-up-874x402.png` is the pair
that matches the report: before, the pad's Start word sits over the popup and header, and ✕'s "Change mode" sits over
Start; after, both are clear.

## What changed

- The lobby's top bar (Copy link, Public, code pill, mode pill) drops to just under the touch pad's shoulder row when the
  screen is on its side (`Menu::pad_drop`). The columns and the relay notice band move down with it (`online::top_h`,
  `online::top`). The title tab stays where it was.
- The lobby's bottom rows (settings cells and Start) end 4 units left of the face buttons (`foot_right` in
  `lobby_foot`). The player columns above keep the full width. At 16:9 the narrower row no longer fits on one line, so
  Start gets its own full-width row under the cells, using frame::foot's existing fallback.
- Prompts over the lobby and the online select (Team up, Kick, Leave, Download, Keep, Tournament format) centre in the
  room under the header (`Menu::popup_room`, `popup_box`). They shrink uniformly when taller than that room. The room is
  set while the lobby draws, through a scoped guard in draw.rs. Elsewhere, popups centre on the whole screen as before.
- hst-play `touch_pad` gains `pad_edges(size, safe)`, which returns the shoulder row box and the face-button left edge
  without the pad being on. The menu tests use it (`safe_reach::touch_grid`).

## Decisions

- Only the online lobby's foot clears the face buttons. The local match-setup screen shares the foot code but is unchanged,
  since nobody asked for it.
- The player columns are not narrowed for the face buttons. The 4P column still sits under them. The user asked only about
  the header and Start.

## Not verified / not 1:1

- No real phone. The checks are desktop `--shot` runs with `HST_TOUCH=1` at phone window sizes. The iOS and Android apps
  were not built or run. Safe-area insets are covered only by the unit test, not by shots.
- The lobby and its layout are ours (front-end, not the original's), so there is no original to match.
- In the narrower bottom row, the Mods cell's word is cut short ("Al...") at both sizes. The Start button's small line is
  tiny at 874×402.
- The 4P column and its pills can still sit under the face buttons (□, ○, △ have their words there). Not part of this task.

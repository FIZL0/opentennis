# B933: Clubhouse page titles and Back from Continue

## Problem

1. Back out of the Continue screen, and back out of a lobby opened from it, should zoom back into the
   Continue tile on the Clubhouse, as other tiles do.
2. A page's top left shows only the name of the tile that opened it. Remove:
   - the "Unfinished match 3-5 · 40-40 · … to serve" chip beside the title,
   - the green "From the save · Back" tab on cards of players back in their seats,
   - "Online lobby" in place of the tile name.

## Reproduced

- New test `back_from_continue_zooms_into_its_tile` in
  `crates/hst/src/play/main_menu/slide/tests_continue.rs` drives the menu and the slide frame by frame.
- On main:
  - The Continue screen's own Back already zoomed into the Continue tile. That half passed.
  - The lobby hosted from a saved online match failed twice:
    - its title tab label was None, so it showed "Online lobby";
    - Back from it came home with no zoom into the Continue tile, with the cursor on Match/Online, because
      resuming cleared the lobby's opener tile.
- Before shot: `context/b933/before-lobby-resume.png` (`HST_MENU=lobby-resume --shot`). It shows "Online lobby",
  the Unfinished match chip and the "From the save · Back" tabs.
- After shot: `context/b933/after-lobby-resume.png`. It shows only "Continue" top left.
- Both shots are in `context/` (git-ignored).

## Fix

- Resuming an online save from Continue records Continue as the lobby's opener tile. Back from that lobby lands
  home on the Continue tile.
- The menu slide carries the Continue tile from Continue's page to that lobby: its colour, its name on the title
  tab, and Back zooms into the tile.
- The online lobby's title tab reads the opener tile's name when a tile opened it, and "Online lobby" only
  otherwise. This applies to every tile-opened lobby, e.g. Find a lobby and Daily.
- The unfinished-match chip and the "From the save · Back" tabs are removed.
- The score stays on the host's Match picker ("Resume 3-5").
- Guests (no picker) get the short score at the head of their Ready button's small line, instead of the full chip,
  which had made that line cramped.
- The `lobby-resume` shot sample opens as from Continue.

## Checks

- `back_from_continue_zooms_into_its_tile` fails on main and passes after the fix.
- Before and after shots as above.

## Not verified

- Front-end menus are ours by project rule, so there is no original to match.
- Not checked live in a real two-machine online resume. Covered by the unit test and `--shot` only.
- A guest's Ready line with the score was not shot, because no guest resume shot sample exists.

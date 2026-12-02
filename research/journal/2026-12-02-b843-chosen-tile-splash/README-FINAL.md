# B843: The main menu's chosen tile stays lit around the title screen

The main menu's chosen tile went missing around the title screen (splash). It was gone after leaving the splash until the cursor moved. Backing out of the main menu to the title screen also hid it. It now stays visible both ways.

## Cause

- The menu slide (`crates/hst/src/play/main_menu/slide.rs`, `Slide::flow`) treated any move off the Clubhouse home as leaving the chosen tile. It ran the F47 tile zoom (`zoom.rs`). The zoom cuts the chosen tile's quads out of the leaving home screen so the morph can become the tile.
- The title screen has no title tab, so there is no morph. The Match tile simply vanished while the menu left (seen in a real-renderer run with `HST_SLIDE_SLOW=8`, Esc on the main menu).
- That also left `Slide::opened` pointing at the splash. The next splash → main menu ran the zoom back in, which keeps the tile hidden while it waits for the morph to land. There was nothing to land.

## Fix

- New `splash_trip` in `slide.rs`. When either side of the change is the title screen (`Screen::Press`), the menus do the plain slide and never the zoom.
- The chosen tile moves and fades with the rest of the main menu, and breathes as drawn.

## Tests

- New `crates/hst/src/play/main_menu/slide/tests_splash.rs`. It runs the real menu draw through the slide frame by frame.
  1. Fresh start: splash, press, main menu. From the first frame the main menu shows, the chosen tile's gold border is there, faded and moved with the menu.
  2. Main menu → splash: the leaving menu keeps its chosen tile for every frame it shows. Then splash → main menu shows it from the first frame.
- Test 2 fails without the fix. Test 1 passed before the fix too.
- `tools/check.sh -p hst slide`: 24 passed.

## Shots

- `context/b843/`, not committed. `run6` (before the fix) shows the main menu leaving for the splash with the Match tile missing. `run7` and `run8` (after the fix) show it lit both ways mid-slide.

## Not verified / not 1:1

- The fresh-start case as reported (first trip from a fresh start, never backed out) did not reproduce. Keyboard shot runs with and without `HST_MENU=press`, with `HST_CALM=1` idle pacing forced, and after idling 35 s on the splash all showed the chosen tile lit from the main menu's first frame. The headless test showed the same before the fix.
- Shot runs read no gamepad (P62). A pad's Start on the splash, touch (phone tap) and the web build were not tried.
- The fix covers every trip after the main menu has been shown once, which is when the zoom state was armed. If the tile still disappears on a true fresh start, the next lead is a pad or touch path.
- Original: none. Menus need not match the original (user 2026-10-12), so there is no comparison with the original game.
- The tests run the menu's draw at a fixed clock, so they show the chosen tile's border on every frame but not its breathing size changing. The breathing scale itself is covered by the hover tests (`clubhouse/tests_hover.rs`), which call the same tile draw at several times; the slide only moves and fades those quads. The menu's clock can't be set from the slide's tests without opening up the mods screen's state, which is outside this task's files.
- The tests switch the screen to the main menu the way the splash's tick does, not by running that Bevy system.

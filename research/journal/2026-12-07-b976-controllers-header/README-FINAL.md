# B976: Controllers header and backdrop

## What was wrong

- The Controllers screen (`crates/hst/src/play/main_menu/assign.rs`) drew a plain outlined "Controllers" title.
- The shared title-tab Back arrow ("<", `title_arrow` from main_menu.rs, drawn for Screen::Mode and Screen::Assign) landed on top of the "C".
- The subtitle ("Singles/Doubles - characters stay on their seats", or "Only your own controllers can move" online) floated beside the title.
- Reproduced in every before-shot (context/b976/run1/assign-*.png).

## Fix

- `assign.rs` now draws the shared top bar via `look::top`: the blue band and the angled title tab, which is the Back hit. It uses the online lobby's blue (`online::LOBBY_BAND`).
- The old title and its own back hit are gone.
- The "<" now sits on the tab before the words, as on the Singles/Doubles screen.
- The subtitle is a white pill with dark words, at the right of the top bar's row (`look::bar_y`), where the lobby's pills sit.
  - It shrinks to the room left of the tab.
  - It is left out when that room is under 80 mockup px (narrow portrait).
- The cards start under the bar: assign's TOP_BAR is now `look::TOP_BAR` (72).
- Test `assign::tests::controllers_have_the_shared_top_bar`:
  - band and tab present;
  - pill right of the tab, inside the view and the bar's row;
  - cards under the bar;
  - covers aspects 4, 21:9, 16:9, 4:3 and 9:16, and singles/doubles/paused.
  - The pause pool test still passes.
- After-shots: context/b976/run2/ (assign, lobby-wait, roster2 x safe area 10%/none x 1280x720 and 1000x760, plus Menu Size 50%, aspect 4:3, and the in-match pause Controllers).

## Backdrop part

reproduced: no

- The user's two screenshots (context/notes/uploads/20261207-100832-image.png Controllers, 20261207-100722-image.png "Match" lobby) show dark shaded bars inside a red frame, with black and white dots outside it.
- Tried, all showing the wall reaching the window's edges, with no dark side bars:
  - safe_area 10% (desktop, 16:9 and 1000x760);
  - HST_SAFE device insets;
  - aspect 16:9 + 10% in a 1000x760 window;
  - aspect 4:3;
  - Menu Size 50% + 10%;
  - Safe Area changed live in Settings (None to 7%, then back to the menu);
  - the in-match pause Controllers (with and without aspect 4:3 + 5%).
- The only dark strip outside the view is the key-legend bar, bled down on purpose.
- The red frame and dotted black look like a desktop window border and wallpaper, not something the game draws. No "menu test" or red frame exists in the code, web/ or tools.
- The "Match" lobby in the screenshot (seat strips, Court/Umpire rows, Start bar) is a layout this branch doesn't have yet (planned as the Lobby/roster screen task), so it couldn't be shot here.
- Code paths checked: assign and the lobby draw the wall through `look::backdrop` (a Span quad, so it bleeds via render.rs/safe_reach). Nothing Centre-anchored darkens the sides.
- No change made for this part.

## Side note

- With a fixed aspect (16:9) plus a safe margin in a 1000x760 window, a blue block shows above the online lobby's title tab.
- The tab's hung part bleeds upward while the band doesn't line up.
- Not part of this task; not fixed.

## Not verified / not 1:1

- The backdrop bug is not reproduced (see above). It needs the setup the user's screenshots came from: platform/build, window size, and settings.txt (aspect, safe_area, menu_size).
- The header is ours (front-end, not 1:1 with the original).

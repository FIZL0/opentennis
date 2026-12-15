# B1113: more menu lists scroll under the finger

**Task**: B1113: the rest of the menu lists get a scroll position of their own. Settings' Controls table, the tournament's "Who's playing?" people list, the online hosts list, Continue's saved-match cards, the Daily page, the Gauntlet ladder page's card, the Challenge match list and the online lobby's rows area now follow a finger drag, as B1091 did for the home list and Settings pages. The list moves pixel for pixel with the finger and the highlight stays on its row. Arrows still move the highlight, and the list moves just enough to show it.

**Bug reproduced**: yes. New tests in `crates/hst/src/play/main_menu/pointer/list_pull_tests.rs` drive a real touch drag through the pointer system on each screen. On the base code:
- Controls, Hosts, Tournament, Daily, Gauntlet and Continue: the rows moved 0 while the finger moved about 11 to 13.5 menu units.
- Challenge: the drag moved the highlight a row instead (sel 1, wanted 0).
- Lobby: the test had no hook to drive.

After the fix all 8 tests pass, the whole main_menu test set (890) passes, and clippy is clean. Logs are in `context/b1113/run1/` (`before.log`, `before-continue-challenge.log`, `after.log`). Captures live in `context/`, not in git.

## How

- `pointer/pull.rs`: a list drawn through `pull::shift` now registers itself (its screen, its band, and which way it scrolls). A finger pull whose start lands on a list drawn there in the last half second is that list's (`pull::takes`). So no screen list needs updating as lists are added.
- Pulls now also go sideways: `Pull.across` and `pull::shift_across` serve Continue's card row. Other lists still step the cursor a row (or a card sideways) per row's width, as before.
- Pages drawn zoomed and scaled out afterwards (the Challenge page on a short or narrow window, and Settings pages and Controls on a portrait view) register their band as it lands on screen (`pull::zoomed`). This also fixes B1091's Settings pages on portrait views, whose drags would otherwise miss.
- The lobby keeps its scroll in the menu's own lobby offset. A pull sets it (`pull::lobby`), and the every-frame "keep the cursor in view" step leaves it alone until the cursor moves (`pull::lobby_held`).
- Per screen:
  - Controls draws its rows at a fractional offset (`controls_up` and `controls_row` in `options.rs`). Reset and Swap don't move the table.
  - The tournament and hosts lists use `home::scrolled_on`. The plain `home::scrolled` wrapper is gone, since nothing else used it.
  - The Challenge list draws its rows at a fractional offset. Its "more above / below" hints come from the rows on view.
  - Daily and the Gauntlet card use a new `daily_challenge::scroll::held` around their existing clip-scrolled areas.
  - Continue's row uses `card_spots_held`.

## Decisions

- Rows only partly in a list's room are hidden, not cut, on the Controls, Challenge, tournament and hosts lists. The menu drawing has no clipping, as in B1091.
- Daily, the Gauntlet card and the lobby already clip, so they move smoothly with partial rows cut off at the edge.
- On the Gauntlet card, with the cursor on the buttons, a moved card stays where the finger left it until the cursor moves. Moving onto the buttons shows the card's foot again.

## Files outside the task's file list

- `challenge_screen.rs`: the Challenge list lives there, not in `challenge_screen/`.
- `home.rs`: removed the unused `scrolled` wrapper.

Both changes are small.

## Not verified / not 1:1

1. Not tried on a real touch screen, and not checked by eye with `HST_TOUCH=1`. Only unit tests through the pointer system and the screens' real draw code.
2. Partial rows at the edges of the Controls, Challenge, tournament and hosts lists are hidden rather than clipped.
3. The tournament's ←/→ moves between the people list and the panel by picking the nearest row, using where the cursor would have scrolled the list, not where a finger left it. This is small, and it only matters after a drag.
4. The original game has no touch, so there is nothing to compare against. Menus are ours to design.
5. Lists still stepping, out of this task: the Mods pages' grids (B1112).

## Spec review

- Fixed: after a drag, the Challenge list's "more below" moved by fewer rows than "more above". Both now move a whole page from the rows on view.
- Filed B1114: the lobby takes any up/down drag on its screen while its rows overflow, even one that starts on the top bar or buttons. The other lists check where the finger went down.
- Kept, though outside what was asked: the removal of `home::scrolled` (clippy flagged it as dead once the tournament and hosts lists moved to `scrolled_on`); the portrait zoom for B1091's Settings pages (their drags missed without it); sideways pulls on any list (where no list takes one, it steps the cursor left or right, as the old drag did).

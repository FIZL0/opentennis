# B1147 — the iPhone still showed the old Match bar and roster

## Report
iOS build 8401 (main 46a67367) on the user's iPhone: the Match top bar still moved when picking Singles (B1116/B1141), the roster's touch Confirm was unclear, and F147, F136, B1079, B1084 did not show. All had passed desktop tests and 874x402 phone --shots. The build does contain those commits (checked with git merge-base); the IPA's only extra is `--features ship` (log level only).

## Cause 1: the bar (reproduced)
- On a touch screen Auto Menu Size is 560 / view height in logical points, at most 140% (B1079). Each screen is then capped where its layout fits (`fit_scale`); the select and its Ready-to-play confirm give up size until their cards fit (B616).
- iPhone 15 Pro on its side: 852x393 points, safe area 59/0/59/21, so the view is 734x372. Match's page got 140%, the select 135%, the confirm 130%. So the whole top bar shrank when Singles was picked, and again when everyone was ready. Same on 15 Pro Max, 13 mini.
- The 874x402 window with no safe area used for the earlier shots gets 139% on both pages, which is why desktop shots never showed it. The scale factor (3) drops out: a touch screen's Menu Size works in logical points.
- Before: new test `roster::ios_tests::the_bar_keeps_its_size_on_iphones` on main's code fails "iPhone 15 Pro: Mode drawn at the select's Menu Size, left 1.4, right 1.35" (context/b1147/test-on-main.txt). Shots at 852x393, scale 3, HST_SAFE=59,0,59,21, HST_TOUCH=1: context/b1147/before2/ (2.png Match page, 4.png select).

## Cause 2: the roster (reproduced in a test only)
- On a phone the on-screen pad is a connected gamepad. Once one of its buttons is pressed in a menu that runs it (the pause menu, the results), it takes the screen's 1P seat (B752, `touch_pad_takes_taps`). From then on every tap counts as that gamepad.
- F147's tap-first flow (no face until a tap, the Confirm button) only checked the keyboard's seat, which is the screen's seat on desktop and in all the tests and shots. With the pad's seat the select fell back to the controller flow: face shown at once, no Confirm, a second tap confirms (F144). That matches "Confirm unclear".
- Before: `roster::ios_tests::the_touch_roster_shows_on_iphones` on main's code fails "iPhone 15 Pro, the on-screen pad's seat: waits for a tap".

## Fix
- `roster/fit.rs`: the select, its confirm and the pages that open it under the same bar (Match's Singles/Doubles, Gauntlet, Challenge, Tournament) take one Menu Size: the largest where the select's cards fit both while picking and on the confirm. iPhone 15 Pro: 130% on all of them. Desktop at 100% is unchanged.
- The online lobby's shared size (B975) uses the same confirm check, so the online select and lobby stay one size.
- `touch_band.rs`: the tap-first flow counts the on-screen pad's seat as the screen's too. A real controller's seat keeps its own flow.
- Spec review: B1084's no-button-art rule also missed the on-screen pad's seat: the Singles/Doubles pill, Leave, Rename and the costume/hand pills drew the pad's buttons. `Menu::art_pad` hides them on the roster card; the test now also counts button art (2 glyphs before, 0 now).

## Check
- New `roster/ios_tests.rs` (3 tests): iPhone 15 Pro, 15 Pro Max, 13 mini, SE sizes and safe areas, Auto Menu Size fitted per screen, taps only; bar same size and same quads on Match page and select; tap-first roster, slim strip, tall pills, Confirm with the keyboard's seat and with the on-screen pad's seat; a real controller unchanged. All fail on main's code where noted above, pass now.
- tools/check.sh -p hst: 1025 tests pass.
- After shots, same command: context/b1147/after/ (2.png Match page, 4.png select, 5.png a face shown with Confirm). Side by side: context/b1147/pair.png (top before, bottom after): before, the "Local" chip and tab shrink from Match's page to the select; after, the bar is identical.

## Not verified / not 1:1
- Not run on a real iPhone: no iOS device here. The shots are a desktop window at the iPhone 15 Pro's logical size, scale 3 and safe area.
- That the user's phone had the on-screen pad holding 1P is inferred (it is what any pad press in the pause menu or results does), not seen; the test covers both seats.
- The Daily challenge's online page also slides into the select and still takes the full 140% (follow-up filed as B1148).
- The pad's button art is hidden on the roster card only; the Ready-to-play confirm, handicap and name-entry screens and the doubles Swap teams pill still draw it for the on-screen pad's seat (follow-up B1149).
- The Confirm button's look is F147's, unchanged; the shots show it, but it is small on the card. The front-end is ours to design (PLAN.md), nothing compared with the original.
- The menus on a phone are a little smaller than before on the Match pages and the select (130% instead of 140/135% on an iPhone 15 Pro).

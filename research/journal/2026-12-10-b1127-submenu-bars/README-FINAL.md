# B1127 — submenu switches beyond Match keep the top bar

## Bug (reproduced)
Follow-up of B1116 (which fixed Match → Singles). Checked the other submenu switches and found two bugs.

1. Desktop (any window off touch): Gauntlet start page → select (Start), Challenge list → select, Daily challenge page → select, Tournament Standings → select. The select showed the title tab's "<" Back arrow, but the page before didn't, so the "<" popped onto the tab halfway through the slide. Match's page has the arrow, so Match was fine. Before capture: context/b1127/before-clip/ (Gauntlet → select, 1280x720, frames 56–76; strip context/b1127/strip-before.png, "<" appears at frame 66). New tests on main's code fail at frame 8 of each slide: context/b1127/test-on-main.txt.
2. Phone worked by taps (HST_TOUCH=1, 874x402): the yellow "< Back" button top left slid out and faded with the old page, then slid back in with the new one, on every submenu switch, Match → Singles/Doubles included (the band stayed, the button didn't). Before clip: context/b1127/after/ph-gauntlet (built before the second fix; strip context/b1127/strip-ph-gauntlet.png; also strip-ph-challenge.png, strip-ph-tour.png). Tests fail without the fix at frame 1 for every page "by taps": context/b1127/test-taps-without-fix.txt.

Also found in tests only: with the on-screen pad showing (not the case in live menus, where the pad is put away since F135), the select after a contest dropped its band under the pad's shoulder row while the contest page didn't.

## Fix
- The local select shows the tab's "<" only where the page before did: Match's page, not a contest's (Gauntlet, Challenge, Daily, Tournament). Its band drops under the pad's shoulder row only after Match's page too; its pills row drops either way. (roster/local_top.rs)
- A new slide rule (slide/back_still.rs): in a plain slide between two pages that both show the same touch Back button, the button stays where it is (as the band does). To or from a page without it, it slides with the page as before. title_bar.rs got a small check for which quads make up the button.

## Check
- slide/tests_submenu.rs extended: Daily, Gauntlet, Challenge, Tournament → select and ○ back to the page; the online lobby's Mode menu opening and closing; R1/L1 across the Settings tabs; Match → Singles and → Doubles. Each runs on a desktop window, a phone with the pad showing, and a phone worked by taps (the touch Back button counted as part of the bar). Every frame shows the same top bar. slide/back_still.rs has its own unit test.
- tools/check.sh -p hst: 1005 tests pass.
- After clips (874x402, HST_TOUCH=1, HST_CLIP): context/b1127/after2/ph-gauntlet, ph-challenge, ph-tour, ph-singles (strips context/b1127/strip2-ph-*.png): Back button and tab still on every frame.
- Desktop after: context/b1127/after/desk-gauntlet (strip strip-after-desk-gauntlet.png): no "<" at any frame.

## Screens reviewed
- Match → Doubles: bar steady; Back button fixed by the slide rule.
- Gauntlet, Challenge, Daily, Tournament → select: fixed (both bugs).
- Online lobby Mode menu: a pop-up over the lobby, no slide; bar steady in test and clip (context/b1127/after/ph-lobbymode). Not changed.
- Settings tabs: switch in place with no slide; bar steady in test and clip (context/b1127/after/ph-settings). Not changed.

## Not verified / not 1:1
- The Daily challenge clip: the HST_MENU=online-daily sample is the online team Daily, where Enter started a match, so the local Daily → select switch was checked by the unit test only, not by a shot.
- Shots are desktop windows with HST_TOUCH=1, not a real phone.
- The pad-showing phone case is only reachable in tests (live menus put the pad away); fixed for consistency.
- The front-end is ours to design (PLAN.md), so nothing is compared with the original.

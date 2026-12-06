# B946 Tournament result screen: Next Match, never Rematch

## Reproduced

Before (main's code): nothing told the end-of-match menu that a cup was on (the cup code only takes its pick and
ignores it), so a cup's match got the plain local pills. A test of what the menu offers with no flag set:
`cup match result screen offers: [Rematch, NewMatch, Menu]` (failed: Rematch offered). After: with the cup flag set
by the menu, `cup match result screen offers: [NextMatch]` (passes). Outputs in `context/b946/before.txt`,
`after.txt`.

## Fix

- The result screen knows a cup's match (`next::set_cup`), set by the front-end every frame from "a cup's match is
  launched and not back yet" (`Menu::cup_end_menu`: the tournament's `playing`), which covers local cups and online
  lobby cups whatever path launched them.
- A cup's match offers Next Match only, offline and online; its note reads "On to the cup's standings". Back from it
  the cup goes on from its Standings, as before (that code already ignored the pick).
- Return to the Menu isn't offered: the cup's code goes back to the Standings whatever is picked, so the pill would
  lie; quitting a cup stays on the Standings (○ Quit).
- After the cup's last match (the final, or the match that knocks you out) Next Match still leads to the Standings,
  then the champion's page, as the cup always did; its note says "On to the cup's standings", which stays true.
- Check: `home_flow/cup_tests.rs` (`cup_match_result_screen_offers_next_match_not_rematch`) and `next.rs`
  `cup_pills_next_match_only` (the menu's choices with the cup flag on, offline and online).

## Not verified / not 1:1

- No in-game screenshot of a cup match's end screen (would need a whole cup match played to its end); checked by the
  tests and the before/after outputs only.
- The end-of-match menu is our own addition (no original to compare against).

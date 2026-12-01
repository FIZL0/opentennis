# F38 — Tournament bracket page, concept K8 option A "Centre court at night" (approved)

## What changed

- `crates/hst/src/play/main_menu/tour_screen.rs`: the Standings page (`Page::Standings`) draws on a night stadium
  sky (gradient from deep blue to plum, a star scatter, four floodlight beams as rotated translucent bands from above
  the top centre). It replaces the frame's wall, the same way Gauntlet's stage does (`arena::over_wall`).
- The bracket: the top half of the draw closes in from the left, the bottom half from the right, one column per round.
  The final sits in the middle under `arena::trophy`, with a gold glow that is brighter once there is a champion.
- Each name is a rounded plate with the character's face (`Cup::played`; the select's "?" tile until the entrant has
  played), and the score. Winners are gold, losers faded, and the next match pulses gold. Undecided lines are dashed
  and read "A or B" when the feeder match's two players are known, otherwise "Winner of semifinal 1". Lines are plain,
  gold where a winner went on. Names squeeze rather than cut, so 16-player draws fit.
- VS bar at the foot: both faces and names, VS, round · length · court, and Play (a tap is Row 0 OK). When the cup is
  won it shows "<name> wins the cup!" and Champion >. The countdown and the grab-a-controller hint sit above the bar.
- Tab (`k.page`) toggles the standings table (`Tour::table`) over the bracket: last result, match n of m, rules, and
  every entrant with face, W/L and games. Back with the table open only closes it. This is handled in `tour_step`
  before the online `cup_step`, so Esc cannot end an online cup.
- Legend: Enter Play, Not here?, Tab Standings, Esc Save & quit (online host: End cup).
- `tour::faces` now loads every played entrant's face.
- New `HST_MENU` shots: `tour-table`, `tour-big` (16 players).

## Tests

- `tour::tests::tab_shows_the_standings_table` added.
- `tools/check.sh -p hst tour` passed (324 tests).

## Checked by eye

- `HST_MENU=tour-standings`, `tour-big` and `tour-table` shots at 16:9, 4:3 and a tall 9:16 window (shots in
  `context/f38/run1` and `run2`, not in git).
- The page area is always wider than tall (`home::span`), so the bracket always lays out left and right.

## Not verified / not 1:1

1. Front-end page, ours to design (PLAN.md). Compared with the concept mock-up, not the original game, which has no
   such page.
2. Before an entrant has played, their face is the select's "?" tile, because characters are picked just before each
   match (F10). A fresh cup therefore shows "?" everywhere. The concept mock-up showed faces for players who had not
   played yet.
3. Tab used to replay the draw reveal. That action is gone; the concept's legend gives Tab to Standings.
4. The font has no "·" glyph, so "Quarterfinal 4 · 1 set · Random court" shows gaps between the parts (same as the
   rest of the menus).
5. Not checked on a phone, or with touch beyond the Play tap target.

## Review follow-ups

- Fixed: with the standings table up, Enter and the Play tap no longer start the match (test covers it); a bye's winner stays plain like its line instead of lighting gold; the VS bar's length now says "1 set of 6 games".
- Left as is: every round's plates shrink together for big draws (one row height keeps both sides lined up), not just the outer round; the gold paths are solid lines with no extra glow; the night sky is drawn in tour_screen.rs and shares no code with Gauntlet's sky; with 16 players in a very short window the smallest plate height could overlap (not seen in the 4:3 and 16:9 shots).

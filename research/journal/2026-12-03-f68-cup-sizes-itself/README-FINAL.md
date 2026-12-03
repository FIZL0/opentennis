# F68 — Tournament sizes itself to the people in it

## What changed

- The cup is the smallest of 2/4/8/16 lines that fits every team (or player in
  singles). The lines left over are byes: that team goes straight to the next
  round. Never computer players. 2 = just a final; 4 = two semis and the final.
  A cup needs 2 entrants to draw.
- Who's playing? has no Cup Size line. □/Tab no longer steps it, and the legend
  drops "Cup size". A guest online sees only Courts, read-only. The count reads
  e.g. "6 players · 8-player cup · 2 byes" (doubles: "6 players · 3 teams ·
  4-team cup · 1 bye").
- `Entry::fill` now drops computer entrants and resizes. add/remove/set_people_on/
  online all go through it. `Entry::step_size` is removed. `SIZES` is now
  [2, 4, 8, 16].
- Continue card: "N players" and "still in X of N" count the people
  drawn, not the cup's lines.
- Old saved cups (with computer players, sizes 4/8/16) still load and play. Cup
  was not changed; tests build such a cup with an `old_entry` helper
  (`an_old_cup_with_computer_players_still_loads`). "Same names, new draw" after
  an old cup ends re-sizes its entry, dropping the computer players.
- The two-sided bracket (one half left, one half right, closing on the final under
  the cup) was already drawn this way by F38/F65. It works unchanged at 2 lines
  (only the final plate) and at 4.
- Doubles: an odd one out still has a computer partner (a team of one person),
  which is not a computer team. 9 people in doubles = 5 teams, so an 8-line cup
  with 3 byes.
- Shot sample `HST_MENU=tour-drawn-N` now puts N people in the cup (2..16).

## Check

- `tools/check.sh -p hst tour`: 47 passed. `-p hst cup`: 34 passed.
- New tests: `tournament::tests::the_cup_sizes_itself_to_the_people_in_it`,
  `nine_people_in_doubles_are_five_teams_with_three_byes`,
  `byes_advance_to_the_next_round`; and `tests/tour_teams.rs`
  `the_cup_sizes_itself_with_byes_and_no_computers` (2/3/4/5 players give 2/4/4/8
  lines; 9 doubles people give 8; no computer entrants; each bye's team is in
  round 2).
- `tools/shot.sh` of `tour-drawn-2`, `-4`, `-5` and `-16` at `HST_SIZE "1280 720"`
  and `"960 720"`: all lay out, both halves close on the final, byes show as
  "Bye". Shots are in `context/f68/` (not committed).

## Not verified / not 1:1

- Front-end screen, ours to design (PLAN.md): there is no original to match.
- Byes are placed at random, one per first-round match. So two bye teams can land
  in the same half and meet in round 2 (e.g. 5 in 8). They are not spread across
  halves, as the task didn't ask.
- The Computer Matches setting stays (F67 keeps it). New cups have no
  computer-vs-computer matches, so it only matters for cups saved before F68.
- An online cup with the host alone in the lobby can no longer be drawn: there are
  no computer players to fill it. It needs a second person.

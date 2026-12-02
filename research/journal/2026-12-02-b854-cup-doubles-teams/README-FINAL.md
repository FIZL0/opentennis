# B854 Cup doubles select: team names over their pairs

Problem: on a doubles cup's select, all four join panels were labelled with team names
(user screenshot: GAMING, GAMING, ass, ass), so each team's name appeared twice.

Change:
- Cards no longer carry the team name. `Menu::tour_card_name` returns no name in doubles,
  so each card's header reads 1P–4P like every other doubles select; the device line sits
  under the character.
- New `Menu::tour_team_names` gives the two sides' names (first side = 1P+2P, other = 3P+4P;
  a computer team shows as "Computer Team").
- New `crates/hst/src/play/main_menu/roster/teams.rs` draws each team name once, centred over
  its pair with a rule out to the pair's edges. `Menu::columns` makes room for a 34 px line
  (cards pushed down, as with the online notice band). In a tall window (two rows of two) the
  second team's name sits in a dark pill on the gap between the rows.
- Kept through the Start zoom-out (Playing) so the cards don't jump.

Match check: menu launch maps seats 1P,2P,3P,4P to match players 1,3,2,4 (`--chars` order),
with pads in seat order. `Pads::slot_of` maps slot 2 to player 3, so 1P and 2P are partners.
A match run with `--chars 0,2,1,3 --names Dad,Grandpa,Dad,Grandpa`, all CPU, showed both "Dad"
players on the near side and both "Grandpa" on the far side (`context/b854/m1.png`).

Tests:
- `tests/tour_teams.rs`: `team_names_over_their_pairs`, `first_pair_partners_in_the_match`
  (asserts `--chars` order, `--pads "k,0,1,2"`, `--names`).
- `tour_setup` doubles test updated: cards no longer named, team names asserted instead.

Shots (`HST_MENU=tour-doubles-pick`): `context/b854/after.png` (1280x720), `wide.png`
(1280x540), `portrait.png` (600x1100); `before.png` for comparison; confirm screen `k2.png`.

Not verified / not 1:1:
- Front-end is ours to design; there is no original equivalent of team names on a select.
- A full menu-driven four-person match could not be driven from a `--shot` run (shot runs read
  only the keyboard, so 3P's seat stays open). Verified instead by the launch-flag test plus the
  match run above.
- The in-match HUD still says "A Team"/"B Team", not the cup's team names (out of scope here).

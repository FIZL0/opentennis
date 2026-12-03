# B856 Doubles cup: each team is two named people

## What changed

- A doubles cup entrant now carries a second person's name: `Entrant::mate`. It is a serde default and is left out of the save when blank, so old saves still load.
- In doubles, "Who's playing?" has "+ Add team". Enter on a team's first name moves on to typing its second name on the same line (the line shows "Ana & Bo_"). After a just-added team's second name, the next team's first name starts. The on-screen keys read "Team: first player" and "Team: second player".
- A saved name picked fills the first team that is one person short, else it starts a new team. Second people are not offered again among the saved names. Computer lines stay "Computer Team".
- The cup names a team of people "Ana & Bo" (`Cup::name`), so the draw, Standings, bracket, vs bar, table and champion pages all show both names. A team with no second name shows just its first.
- The select labels each pair "Team 1", "Team 2" and so on (`Cup::team`, counting teams of people in the order named; a computer team keeps its "Computer Team N" name). Each card shows its own person's name: 1P and 3P show a team's first person, 2P and 4P its second.
- `--names` passes all four people's names, each on its own person's character, in the match's player order (a side's first players, then their partners, the same order as `--chars`). A computer team's slot, or a slot for a second person with no name, is blank.
- Old saves with one name per team load: that name is the first person's and the second is blank (test `a_one_name_team_save_loads`).
- The setup help text now says each line is a team of two people, named in pairs. The sample cup for the `HST_MENU=tour-doubles-*` shots gives each team a second person.
- Tests: `tour_teams` (`four_names_make_two_teams` types four names, draws, and asserts the team labels, the four card names and `--names`; plus `team_names_over_their_pairs`, `first_pair_partners_in_the_match` and `a_one_name_team_save_loads`). `tour_setup`'s doubles test is updated for the labels, card names and `--names`. `tools/check.sh -p hst tour`: 38 passed. The tournament, names, cup and osk filters pass.
- Shots (in `context/b856/`, git-ignored): the doubles cup select at 16:9 (1280×720) and 9:16 (540×960) shows "Team 1" to "Team 4" over the pairs with Dad, Mum, Grandpa and Nana on the cards, and the labels and names fit. The setup page shows "Dad & Mum" lines and "+ Add team". The bracket shows "Dad & Mum" vs "Grandpa & Nana".

## Not verified / not 1:1

- Front-end only: "Who's playing?", the select labels and the cup pages are ours to design (PLAN.md). The original has no equivalent.
- `--names` follows the match player order, like `--chars`, rather than literal seat order 1P to 4P. The brief's "in seat order" could also mean the latter. This was chosen so each name lands on its own person's character.
- Not checked in a live match with name tags drawn. No PCSX2 run was needed for this front-end change.

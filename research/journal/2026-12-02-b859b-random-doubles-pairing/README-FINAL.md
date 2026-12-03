# B859b: Random doubles pairing

## What changed
- `Entry::paired(seed)` (crates/hst/src/play/tournament.rs): in a doubles cup, shuffles the people list (`people_names()`) with the draw's `Dice` (SplitMix64) seeded from the menu's dice(), never the sim RNG, then `set_people` on a clone. Consecutive pairs become teams; an odd one out gets a computer partner (empty mate). Singles come back unchanged. Online cups (any entrant with a peer machine) are unchanged too, because `set_people` drops online peers.
- `tour_drawn_cup` (crates/hst/src/play/main_menu/tour.rs) is now `Cup::draw(entry.paired(dice()), dice())`, so Draw and Re-draw both re-pair. The Who's playing? list (`tour.entry`) is untouched; Change players goes back to it as typed. Teams stay together for the whole cup because the cup stores the paired entry.
- Tests (crates/hst/src/play/main_menu/tests/tour_teams.rs): `four_names_make_two_teams` now reads the teams from the drawn cup instead of assuming input-order pairs. New `draw_pairs_people_at_random`: 6 people make 3 teams of 2, each name once, list unchanged; 20 seeds give more than one pairing and more than one bracket; 5 people leave one with a computer partner; singles unchanged.
- `tools/check.sh -p hst tour`: 41 passed.

## Not verified / not 1:1
- Front-end feature of our own. The original has no named-people doubles cup, so there is nothing to verify against the original. It doesn't touch the sim RNG or match timing.
- Online doubles cups are not randomly paired; they are kept as entered.

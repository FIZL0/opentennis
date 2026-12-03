# B867: Online doubles cup: Draw pairs people by machine

## What changed
- `Entry::paired(seed)` (crates/hst/src/play/tournament.rs) used to return an online cup unchanged. Now, in doubles, it splits the people list (`people_on()`, the (name, machine) pairs) by machine: people on the host's machine (typed names, and the host's own lobby person with peer "host") and people away (a friend on their own machine, e.g. "p2").
- It shuffles the host's people with the menu's dice, then pairs them in order. Offline everyone is on the host's machine, so this is B859b's draw with the same dice sequence and the results are unchanged.
- Each away friend gets a line of their own, with a computer partner. A cup line plays on one machine, so a friend never shares a team with a host-side person.
- The result is built with `set_people_on` (B866). Its rule: people in list order; each joins the team still one short on their own machine, else starts a new line. When the host's lobby person joins a typed name's open line, they swap to lead it, so their peer stays on the line's first person. The online cup seating and the lobby follow (`cup_page_follow`) find a lobby person's line by `peer`, so that must hold.
- Test (crates/hst/src/play/main_menu/tests/tour_teams.rs, `online_draw_pairs_people_on_their_machines`): Ann (the host's lobby person), Bo on p2, and typed Cy, Di, Ed make 3 teams for every seed. Bo is alone on p2, Ann leads their team, each person appears once, and different seeds pair differently.
- Design choice: one machine per line, so a friend on another machine always plays doubles with a computer partner.

## Not verified / not 1:1
- Front-end feature of our own. The original has no named-people online doubles cup, so there is nothing to verify against the original. It doesn't touch the sim RNG or match timing.
- Tested with unit tests only. Not tried in a live two-machine online cup. Online cup matches currently seat one seat per line, so how a doubles line is played across machines was not exercised.

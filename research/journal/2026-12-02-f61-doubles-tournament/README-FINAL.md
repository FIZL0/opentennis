# F61: Doubles tournament, 2v2

## What changed
- Tournament setup gets a "Matches: Singles/Doubles" row (hidden for online cups). In Doubles each name is a team of two; computer entrants show as "Computer Team N"; the foot counts teams.
- The cup saves `doubles` in its rules and each entrant's partner pick (`Cup::partners`); both use serde defaults, so old saves load as singles.
- Before each cup match the select opens four seats: teams are seats 1–2 and 3–4 (match order 0,2,1,3). A person picks both of their team's characters (the partner card comes up once they're ready), or a second person joins the partner seat. □ moves a person who is not ready yet from one team's partner seat to the other team's free one. A person's presses never pick for the other team's computer partner. CPU teams get random non-clashing picks (random_picks4).
- The bracket, the VS bar, the champion bar and the Champion page show two faces per team. The Continue Cup card says "Doubles Tournament".
- Skipped matches (Skip setting) play out unseen as doubles (`PlayOut::with_partners`, in hst-play play_out.rs).
- Tests: menu test `a_doubles_cup_from_setup_to_its_first_match` (Tournament → Doubles → teams added → draw shows teams → pairs picked → launch with doubles on and four chars; save reloads as doubles); `a_doubles_cup_keeps_its_pairs`, `four_random_picks_never_clash`, `a_skipped_doubles_match_plays_to_a_winner`.
- Sample screens: HST_MENU=tour-doubles-{setup,standings,pick,champion} (shots in context/f61/, not committed).

## Not verified / not 1:1
- The whole feature is front-end. The original has no doubles cup, so there is nothing to match. The menus are ours to design (PLAN.md).
- Online cups stay singles; the Matches row is hidden there.
- The □ "move to the other team" press is not shown in the select's legend.
- On the partner's card, the team name shows only when a person holds that seat; a CPU partner shows its character only.
- The skipped doubles play-out was only checked to reach a winner, not against a real doubles match.

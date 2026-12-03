# B855 Doubles cup: a team is the same two people for the whole cup

## What changed

- New module `crates/hst/src/play/main_menu/roster/pairs.rs`. `Pairs` is kept in the menu's `Tour` state as `tour.pairs`.
  It remembers, per doubles-cup team (entrant), the two controllers (keyboard/pads) on its two seats when its match
  starts (`Menu::tour_keep_pairs`, called from `tour_go`). It is keyed to the cup's draw seed, so a new cup starts empty. Once known, a team's people never change (later matches only fill a seat still unknown).
- When a later match's select opens (`tour_launch_pairs` → `Menu::tour_seat_pairs`), a team that has played gets those
  same controllers on its side's seats (1P+2P for the first side, 3P+4P for the other), with no re-joining and no □
  swap. A team new to the cup still waits for its people to join. A controller already seated (one person who played
  for both teams in this match) sits only on the first.
- A one-person team (partner picked by that person) keeps just that controller. A second person can still take the
  partner seat with ✕, and is then remembered from that match on.
- Setup text in `tour_screen.rs` now reads: "Doubles: each name is a team of two people. They join for its first
  match, then sit together on its side for the whole cup, picking both characters before each match. The lines past
  the last name are computer teams." (The old "one person for both or one each" is removed.)
- Test: `tour_setup.rs` `a_doubles_teams_people_stay_partners`. Four two-person teams; round 1 joins and plays both
  semis; the final's select has each winner's two pads on its own side without joining; a beaten team's pad finds no
  seat. Verified that it fails with the seating call disabled.

## Not verified / not 1:1

- The memory is per session, not saved with the cup. A cup resumed from Continue (or after restarting the game) asks
  the teams to join again, because controllers are not stable across restarts.
- A remembered pad that is unplugged keeps its seat on the next select. Its teammate or Back can't free it from
  another pad. Not tested live.
- Front-end only, so no comparison with the original was needed (the original has no doubles cup with this flow).
- Not looked at in a running build; menu tests only.

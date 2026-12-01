# F32b — Who serves first (menu side)

## What landed

- Shared draw in `crates/hst-base/src/first_serve.rs`: `random(human, doubles, dice)` picks a menu player, and `slot_of` maps that player to a match slot. In doubles 1P, 2P, 3P, 4P map to slots 0, 2, 1, 3; the teams are 1P+2P and 3P+4P.
- Rule: the default is Random only when both sides have a person. If a side is all computer players, 1P's side serves first (no flag, the original's start).
- Offbeat Rules gets a "First serve" pill (Random / 1P / 2P / 3P / 4P, only players on court) in any local match. It overrides the default. A pick counts in "Rules (n on)".
- Local menu in `crates/hst/src/play/main_menu/first_serve.rs`. Menu fields `first_serve` (0 Random, 1-4 player) and `serve_dice`. The dice are thrown with std's `RandomState`, not the match RNG, when setup reaches the confirm screen (all picks ready, 1P's ↓ to the strip, or any ready person's ↓ in `tour.rs`). Menu::args passes `--first-server`.
- Confirm strip: with no rule on, the Offbeat Rules cell's value is "1P serves" (it fits at 4:3, where a chip after "None on" didn't); with rules on, the value is "N on" and a chip "2P serves" comes first, gold when First serve picked it, grey for Random or the default. Shots at 16:9 and 4:3 (`context/f32b/`).
- Rematch: no new throw, so a rematch keeps the same server. A saved match keeps it through its start flags. Continue restarts from them. `save_game.rs` needed no change.
- Online: `Room` gets `first_server` (match slot, left off the wire when 0). The host draws it at start (`Room::draw_first_server`, own dice, not the match seed) after the computer seats are filled. `netplay::flags` adds `--first-server` from the room, so every machine starts with the same server. Online has no Offbeat rules, so it is Random or 1P only.

## Tests

- hst main_menu `first_server_random_and_the_rule_reach_the_match`.
- hst-base: `first_serve` unit test; `the_hosts_first_server_is_random_with_a_person_each_side`; the three-peers net test now checks that all peers' Start rooms share the host's first_server.
- hst-play `offbeat_first_server_comes_from_the_hosts_room`.
- Screenshots of the menu and confirm strip are in `context/f32b/` (scratch, not in git).

## Not verified / not 1:1

- The online lobby cannot show the server before Start, because the host draws it at the start.
- Rematches keep the same Random server rather than drawing again. This is my reading of "rematches keep it"; it is a choice, not from the original.
- No original to compare. The menu is ours. The original always has 1P serve first, and that stays the behaviour against the computer.

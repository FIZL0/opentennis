# F69 — Online lobby: team-up rooms against the computer show only 1P and 2P

Task: F69, online lobby in team-up modes against the computer (Daily challenge, and Gauntlet / Challenge
teamed up from the Online menu).

## Problem

In team-up lobbies the 3P and 4P cards showed "Waiting for a player". Those seats are always the computer's,
so the cards were misleading, and a third person could even join (and only watch).

## Changes

- New `crates/hst/src/play/main_menu/online/team_cards.rs`: `people_only(room)` decides that a room shows only
  1P/2P. It is true for a team-up mode with no person in 3P/4P, except a lobby opened to online from a
  Gauntlet/Challenge page, whose 3P/4P hold the match's computer players (B838/B839 keep those four cards, a
  user decision). A person already seated in 3P/4P, before the host switched to team-up, keeps their card.
- `Menu::lobby_cards()` feeds the select's columns (`menu_impl.rs` `columns`). The two cards take the row the
  four had, at any aspect ratio, with uniform scale (the existing columns layout).
- The host's lobby seat items, the join seat for a second local player, and a guest's Swap team stop at the
  shown cards.
- "N of M ready" (`lobby.rs` `ready_count`, now also the extracted `ready_line`) counts only the people's side
  in a team-up room: people's seats plus open 1P/2P, never computer players. "+N COM" counts only shown open
  seats.
- `crates/hst-base/src/net.rs`: `Room::team_full` and `TEAM_PEOPLE = 2`. The host refuses a join past two
  people in a team-up room ("the team-up lobby is full (2 players)"). A second local player past two gets no
  seat. The lobby list shows a team-up room as 2 seats.
- `HST_MENU=lobby-daily` sample for shots.

## Verified

- `team_cards::tests::daily_lobby_draws_two_cards`: a Daily room draws 2 seat items, 2 columns and plates at
  21:9, 16:9, 4:3 and 9:16, with the ready line "0 of 2 ready". Versus doubles still draws 4 and "0 of 4 ready".
- `team_cards::tests::team_up_hides_3p_and_4p`.
- `net` test `team_up_takes_two_people`.
- `tools/check.sh` for `main_menu` and `hst-base` passes.
- Shots (git-ignored, in `context/f69/`): `daily.png` (16:9, two cards, "Everyone ready"), `daily-tall.png`
  (9:16), `versus.png` (four cards).

## Not verified / not 1:1

- Front-end only. The online lobby is ours to design (PLAN.md), so no comparison to the original game was needed.
- The join refusal is tested at the Room level (`team_full`, repick, listing), not with a live two-machine join.
  The refusal message text is ours.
- Lobbies opened to online from a Gauntlet/Challenge page keep four cards, because 3P/4P show the computer
  players (B838/B839). This is deliberate, not hidden.

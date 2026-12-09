# B935 Online Tournament and team-up lobbies kept across menus

## Bug (as reported)

- With the Online toggle on, ○ out of an online Tournament lobby or a team-up lobby (Challenge, Gauntlet, Daily) still left it. With others in, it asked first. The next tile then made a fresh lobby.
- Match's lobby was already kept (B929). The cup and team-up lobbies were not, found in B929's review.

Reproduced: yes.

## Reproduction and proof

- New tests: `crates/hst/src/play/main_menu/online/kept/cup_team_tests.rs`.
- On the base code, `tools/check.sh -p hst cup_team_tests` failed 2 of 3:
  - `a_tournament_lobby_is_kept_and_its_page_comes_back`;
  - `team_up_lobbies_are_kept_and_reopened`.
  - Both panicked with "no leave prompt: [Sound(2)]": ○ raised the leave prompt.
- After the fix: all 4 pass (one guest test added). All 676 `main_menu` tests and 170 `online` tests pass.

## Cause

- `keepable()` in `kept.rs` left out any lobby with `tour.online` set, or with a room team mode.
- The cup's ○ paths called `ask_leave` directly:
  - `cup_leave`, for the host's Who's playing? page and its F76 Singles/Doubles popup;
  - the guest's ○ in `cup_step`.

## Fix

- `keepable()` now keeps any lobby before its match, except:
  - a cup that is drawn (the lobby's cup text is set, or the online cup is drawn here);
  - a team run with its pages up (the host's `team.on`, or the lobby's run text is set);
  - a lobby opened to online from a Gauntlet or Challenge page (`team.open`), which has its own way back.
- `keep_lobby` sets an online Tournament lobby's page state (the Tour) aside in the kept lobby. The offline Tournament then has a clean one while the lobby is kept. `kept_back` puts it back.
- `reopen_kept` opens a Tournament lobby on its Who's playing? page (`Screen::Tournament`) instead of the select.
- `cup_leave` and the guest's ○ in `cup_step` go through `back_out`: keep the lobby, else ask as before.
- The guest's legend on the cup page says Back when the lobby can be kept, Leave otherwise.
- Old test `back_on_the_select_goes_where_it_came_from` (`online/tests.rs`) updated: Back from the Tournament lobby now keeps it (`SteppedAway(true)`) instead of Leave.

## Decisions

- A cup under way, or a team run with its pages up, still asks before leaving, like a started match.
- A team-up guest only sees the Gauntlet pages while the host has them up (the run text is set from the host's Setup page on). So a guest's ○ there still asks. `team.rs` was left unchanged for that reason.
- Lobbies opened to online from a Gauntlet or Challenge page are not kept. They keep their own page flow back, as before.
- Taking the Tour out loses no offline Tournament progress: opening the online cup had already replaced that state.
- A ○ on the F76 Singles/Doubles popup from the Tournament tile now keeps the lobby too. The next tile reopens it with the popup still up.

## Not verified / not 1:1

- Not compared to the original game: online lobbies are our own front-end addition, with nothing to match.
- Not looked at on screen, and no real relay round-trip (no live two-machine lobby in an unattended run). Checked by the menu's commands in unit tests: "no new relay connect" means only `SteppedAway(false)` is sent on reopen.
- A guest of a team-up lobby keeping it is covered only through the shared lobby/select ○ path (`back_out`), not by a dedicated guest test.
- Before/after logs: `context/b935/before.log` and `context/b935/after.log` (scratch, not in git).

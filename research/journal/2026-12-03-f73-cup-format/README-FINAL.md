# F73: online lobby Tournament asks Singles or Doubles

Task: in the online lobby, the Tournament mode button opens a second menu to choose Singles or Doubles. Back returns
to the mode menu. The chosen format is the one the tournament plays.

## What changed
- `crates/hst/src/play/main_menu/online/cup_format.rs` (new): the "Tournament" popup (Singles / Doubles / Back) over
  the lobby.
- Reached two ways:
  - The host's mode pill in a plain Doubles lobby used to go straight to Tournament. It now opens the popup. Back
    closes it and the lobby stays on Doubles (a plain lobby has no mode menu).
  - The Team up menu (the mode menu of team-up and Tournament lobbies) has a "Tournament" row between Daily
    challenge and Singles. Choosing it opens the popup in place of the menu. Back returns to the Team up menu on its
    Tournament row.
- Choosing a format:
  - Not in Tournament yet: the lobby goes to Tournament (out of team-up) with that format.
  - Already in Tournament: the popup opens on the current format and only changes it. If the host's Who's playing?
    page is up but not drawn yet, its lines are re-paired or split to match.
  - Refused, with a sound and a reason on the status line, when a cup is already drawn or when the people don't fit a
    singles cup.
- The format is stored per session on the host (team state `cup_doubles`), Singles by default. Start's Who's playing?
  and Host a tournament's page use it, not an offline cup's choice.
- Online doubles cups: a team is one machine's people. A typed name joins the host's team. A friend alone on their
  machine gets a computer partner. A match lines up four seats, each team's two together, in room order
  [team A 1, A 2, B 1, B 2]. The launch keeps both characters per team for the bracket faces and writes the names in
  match order.
- Tests:
  - `team.rs`: `tournament_asks_singles_or_doubles`.
  - `cup.rs`: `doubles_cup_lines_up_teams`.
  - Existing lobby tests updated for the 6-row Team up menu and the popup step.
  - `tools/check.sh -p hst main_menu::online`: all pass.
- Spec review fixed two issues: a failed Singles switch was ignored and left the menu and the page disagreeing (now
  it is handled), and a refused change looked like a cancel (now it says why on the status line). A test check that
  nothing is sent on the first press was restored.
- Kept on purpose: the Tournament row in Team up. It is the Tournament mode button of those lobbies, and Back
  returning to "the mode menu" needs it.
- Filed F76: the Clubhouse's Tournament tile and Host a tournament still open a singles cup without asking.

## Not verified / not 1:1
- Not played over two machines. Only unit tests cover the online path.
- A doubles cup with three or more machines online has not been tried live.
- The popup's look has not been screenshot-checked at odd aspect ratios. It uses the shared rows popup, which already
  scales.
- The original game has no online mode, so nothing here is 1:1. The front-end design is ours.

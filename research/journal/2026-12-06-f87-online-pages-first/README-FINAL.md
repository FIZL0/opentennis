# F87: Online mode pages flow like offline

With Online on, the Clubhouse mode pages now open the same way they do with Online off. The lobby (invite code,
seats, join bars) opens where the page would otherwise go on to the character select.

## What changed

- With Online on, the Clubhouse's Challenge, Gauntlet and Daily tiles open their own page first: the Challenge
  match list, Gauntlet Setup/Ladder, and the Daily page. This matches Online off.
- Match already opened its Singles/Doubles pick, and Tournament already opened the cup's Who's playing?, so both
  are unchanged.
- The lobby opens at the character select:
  - Challenge and Gauntlet open to online, the same path as their △ "Open to online" button. The lobby seats the
    chosen match's or next rung's computer players.
  - The Daily page's Play hosts a lobby teaming up on the Daily challenge.
- Code: new module `crates/hst/src/play/main_menu/clubhouse/page_first.rs` (`club_page_first`, `club_page_open`,
  `club_lobby_at_select`, `club_played_alone`). Hooks sit at the top of `contest_challenge` and `contest_gauntlet`
  in `contest.rs`, and in the Daily page step in `daily_challenge/page.rs`.
- If the host plays alone from such a lobby (nobody joined, `open_alone`), a flag keeps that visit's next character
  selects local until the player returns home. The page does not bounce back into a lobby.
- A kept lobby (B908) still reopens straight from the tile.
- Who's-playing chip: with Online on, it reads "Joinable: CODE" (the session code) on mode pages and their deeper
  pages, including the lobby the player hosts. In a lobby someone else hosts, it reads "Online".
- The title bar keeps `&'static str`, so the chip strings are cached per code. Each distinct code is leaked once.
- Tests: `crates/hst/src/play/main_menu/clubhouse/tests_page_first.rs`. They check that each tile lands on its page
  and not the lobby, that the lobby opens at the select, that a game played alone stays local until home, and that
  the chip shows the code.
- The old F53 test `online_tiles_open_lobbies_and_come_home` was updated to the new flow.
- `tools/check.sh -p hst main_menu`: 714 passed.

## Not verified / not 1:1

- Front-end only. Menus are ours to design (PLAN.md), so there is no comparison with the original game. Not checked
  by eye in a running build; no screenshot taken. Tests only.
- Tournament still shows the Mode menu over Who's playing? first when opened online. This is the F76/B938 user
  decision, kept. The page itself is the options page.
- Tournament online hosts its lobby as the cup page opens (guests are listed on Who's playing? as they join), so it
  stays that way: no lobby roster is shown there, which is what the task asks.
- Backing out of a Daily lobby opened this way goes home, not back to the Daily page.
- Gauntlet and Challenge lobbies: Start still opens the mode's page once more for the team (existing Open to online
  behaviour).
- The lobby only exists from the character select on. Friends cannot join while the host is still on the options
  page, even though the chip already shows the code.

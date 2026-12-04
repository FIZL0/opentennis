# M210 — Join by code opened from Find a lobby

## What was wrong

- Join by code's keys page, opened from Find a lobby, was drawn over the home screen. During the slide it came in over the wrong page, and its Back went home instead of back to Find a lobby.
- The home-screen fallback for the page under Join by code named the Join by code tile, which has not been a home tile since M209.

## What changed

- New flag `from_find` on the online View state (`crates/hst/src/play/main_menu/online.rs`). Set when Find a lobby opens Join by code (its pill or □). Cleared when the Online page list opens it (`Row::JoinCode`) and when its Back is taken.
- Back from those keys (`code_back`) now calls `code_to_find` (`find_page.rs`): back on Find a lobby, cursor on its Join by code pill, the lobby list and its search kept, `go` = Find. Find's own Back still goes home.
- `main_menu.rs` draws Join by code over `under_find()` (Find a lobby's page, on its Join by code pill) when `from_find` is set. Otherwise it draws over the home screen as before.
- `under_code`'s fallback (no tile remembered) is now the Match tile (`Row::Local`), as `online_home` uses, instead of Join by code.
- Test `find_offers_join_by_code` (`online/tests.rs`) now checks that Back lands on Find a lobby's pill with the list kept, and that Find's Back then goes home.

## Checked

- `tools/check.sh -p hst main_menu::online` passed (116 tests).
- `--shot` run with `HST_MENU=lobbies-more`: Tab to open Join by code, Escape to go back.
  - Mid-slide frames show only Find a lobby's and Join by code's pages, with no home screen.
  - The open page shows the code keys.
  - After Back, the Find a lobby page is up with Join by code highlighted.
- Shots are in `context/m210/run3/` (not committed).

## Not verified / not 1:1

- Menus are ours (PLAN.md: the front-end need not match the original), so nothing here is compared to the original game.
- Not checked on a phone/touch layout or with a real network search running. Only the scripted shot list was run.

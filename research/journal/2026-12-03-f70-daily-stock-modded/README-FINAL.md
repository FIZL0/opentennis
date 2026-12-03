# F70 Daily challenge: Stock and Modded

The Daily challenge now has two kinds, picked on the Daily page with △ (legend: "Stock / Modded"), the same way □
swaps Singles and Doubles. The page opens on Stock each time; the choice isn't kept between visits.

## What each kind does

- **Stock**: the day's computer players are always the date's stock draw. The catalog is ignored. Mod characters are
  greyed out on the roster, a kept mod pick is not seated, and the launch refuses a mod pick as a last guard.
- **Modded**: F59's behaviour, unchanged. Store characters are drawn and downloaded, and any pick is allowed.

## Saves

- `Saved.run` and `Saved.doubles` are now the Stock daily's runs.
- New `Saved.modded` (Runs: run, doubles) holds the Modded daily's runs.
- `Saved.lineup` stays the Modded lineup.
- The Stock lineup is a pure function of the UTC date, so it is not saved; nothing can change it during the day.
- A save from before F70 (no `kinds` flag) has its runs moved to the Modded daily, because they drew from the store.

## Boards

- Four boards per day. Modded singles and doubles keep the old online record names (the day's own key).
- Stock singles and doubles use the day key with an "s" suffix (`board_day`), e.g. relay record `dc120261203s0`.
  That is still within the 15-character key-seed limit noted in `hst-base` `net/daily.rs`.
- Team up's team run is stock-only and now posts to the Stock singles board. It used to post to the one shared
  Singles board.
- An earlier day's unposted runs go to their own kind's board.

## Tests

- `crates/hst/src/play/main_menu/daily_challenge/tests_kinds.rs`: `daily_kinds_stock_lineup_ignores_the_catalog`,
  `daily_kinds_stock_refuses_a_mod_pick`, `daily_kinds_runs_and_boards_apart`.
- Existing tests that cover mod picks or store draws now switch to Modded first.
- `tools/check.sh -p hst main_menu`: 578 passed.

## Shots

Not in git. In `context/f70/`: `stock.png`, `stock-board.png`, `modded.png`, `modded-doubles-board.png`,
`stock-4x3.png`. They show the page with each kind; the pills fit at 16:9 and 4:3. Taken with `HST_MENU=online-daily…`,
plus the new `HST_DAILY_MODDED=1` for the Modded page (`HST_DAILY_STORE=1` implies Modded too). A `-modded` HST_MENU
name would need `setup.rs`'s fixed list, which is outside this task's files.

## Not verified / not 1:1

- The Daily front-end page is ours to design; there is no original to compare against.
- The live online Stock boards were not exercised against the real relays. The tests never reach the network.
- Game versions from before F70 read and post only the old boards (now the Modded ones): their runs, stock or not, land there until they update.
- Team up's team runs moved boards: old days' team entries stay on the Modded singles board.

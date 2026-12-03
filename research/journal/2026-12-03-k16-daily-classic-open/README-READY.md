# K16: Daily board split into Classic and Open

Concept task. The question: the Daily challenge leaderboard should have a Classic board (disc characters only) and an
Open board (disc plus public mod store characters). Private mods count on neither board.

## What's there today

- F70 already has two daily kinds, Stock and Modded (`crates/hst/src/play/main_menu/daily_challenge/kinds.rs`; the
  pill is drawn in `daily_challenge/draw.rs`).
- Stock: disc characters only, stock opponents, its own board (record day + "s").
- Modded: any character on this machine, including private mods (`daily_challenge/pick.rs`: `daily_barred` only bars
  other machines' mods and costume packs). Store opponents are drawn from verified store mods
  (`daily_challenge/store_foes.rs`).
- Board entries (`crates/hst-base/src/net/daily.rs`, `Entry`) name a mod by its bare id, not the store's author/id
  key. The board has no server (pkarr records), so it trusts each game.
- Installed store mods are tracked in the mod screen's `have` map, keyed author/id.

## Options (published on the concept page)

Concept page: https://claude.ai/artifact/EQ5RAH3vNKFZbf1MjcooMY

- **A (recommended).** Rename Stock/Modded to Classic/Open. On the Open roster, lock non-store mods with a one-line
  reason. Board entries carry the store name, and the board drops entries whose character is not on the store.
- **B.** As A, but private mods play an unranked practice run that uses the day's Open run, and show greyed on the
  board.
- **C.** Drop the kind pill. One run a day with stock opponents, and a board with Classic/Open tabs. Disc-character
  runs post to both boards; store-character runs post to Open only. This drops the F59/F70 store opponents.

Why A: it is the rule as asked, with the least change. B adds a mode and a way to lose your run by mistake. C throws
away store opponents. B can be layered on A later.

## Shots

Real `--shot` captures of the Daily page and the Gauntlet roster with mods, taken with a fresh release build, in
`context/k16/`:

- `stock.png`, `stock-board.png`: Daily page and board, stock.
- `modded.png`, `modded-board.png`: Daily page and board, Modded (`HST_DAILY_MODDED`).
- `roster.png`: Gauntlet roster with mods.
- `b_page.jpg`, `b_roster.jpg`: the same views as captured for the concept page.

The "after" views in the concept page are hand mock-ups in the game's style, not renders from the game.

## Not verified / not 1:1

- The Daily challenge and its boards are our own front-end, with no original counterpart, so there is nothing to match.
- The mock-ups are hand-drawn, not rendered by the game.
- Whether an edited copy of a store mod can be told apart (by file hash) was not checked. The board trusts each client
  today.

## State

READY. Waiting for the person to pick an option (A, B or C).

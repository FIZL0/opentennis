# F79 — Modded daily is its own daily, not the stock one with mods mixed in

## What changed
- The Modded daily (Singles and Doubles) draws all its computer players from the mod store catalog (`store_foes.rs`: `lineup` / `catalog`). Each character is placed by a hash of the date plus its store key, so every machine gets the same players.
- A catalog smaller than the 10 places wraps round. A tier's two players are never the same character while there are two to choose from.
- Stock fallback applies only when the catalog is empty, or for a character that can't be fetched (`Lineup::stock_for`). That fallback comes from the Modded daily's own stock draw (`fallback`).
- Tiers (courts, umpires, grades, order) come from `tiers_for(day, modded)` and `team_pairs_for`, seeded with "hst-daily/modded/1/<day>". The Stock daily keeps its old seed "hst-daily/1/<day>", so its draw is unchanged.
- The pool includes unverified store characters (ones in open upload PRs), not only those on main (user, 2026-12-04). When a character is on main and in an open upload, main's copy is used. Joke characters (source JOKE) are still skipped.
- Team up runs stay stock, because other lobby machines may not have mods. Leaderboards stay separate (F70's boards, unchanged).
- Page text in `draw.rs` now says the Modded daily's opponents are all mod store players.

## Commits (on main)
- be2567c0, 85fe9693, 5ecd84a6.

## Reproduction
- This session was reopened after the runner saw no journal or follow-up. The code was found complete.
- `tools/check.sh -p hst daily` passes 760 tests.
- New or covering tests: `daily_store_small_catalog_only_store_characters`, `daily_store_catalog_of_the_listing`, `daily_store_failed_fetch_falls_back_to_stock` (tests_store.rs), and `daily_modded_tiers_differ_from_stock` (tests_pick.rs).

## Not verified / not 1:1
- Front-end feature. The original game has no daily challenge and no mod store, so there is nothing to verify against the original (PLAN: menus are ours to design).
- Not played live against the real store in this session. The tests use stub listings.

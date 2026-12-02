# F59 Daily challenge: opponents from the mod store

## What changed

- The Singles and Doubles daily's computer players are drawn from the stock characters plus the mod store's catalog together. New module: `crates/hst/src/play/main_menu/daily_challenge/store_foes.rs`.
- The catalog is the store listing's character mods on `main`: verified merges only, the same list for every player. Unmerged PR uploads, courts, umpires, texture packs and joke characters are left out. One entry per mod id (the first store key in order).
- The draw: each candidate (stock `disc/N`, store `mod/<author>/<id>`) gets a score from a hash of the UTC date and its own key (FNV, then a splitmix64 finaliser). The lowest 5 are the tiers' players, the next 5 are the Doubles partners. The costume comes from a hash of date and key. The catalog's order doesn't matter. A newly merged mod only changes the day if it draws in among the picks.
- With no catalog (the store can't be reached, so the listing comes back empty), the day is the old stock draw (`tiers()` / `team_pairs()`). Offline players all get the same stock day.
- The lineup is saved with the day's runs once drawn, and kept once a run of the day has started. A catalog change mid-day never changes a run under way. While no run has started, the lineup is redrawn on page open.
- Before a tier starts, its mod characters that aren't installed are downloaded through the Mods page's own download queue. A Reload then brings them onto the roster, and the roster opens for the tier. Meanwhile the page's status line reads "Getting <name> from the mod store for this tier." with the download's progress, and Play and the Singles/Doubles swap are refused.
- A download that fails, a mod the store no longer lists, or a mod that doesn't play here (e.g. a costume pack) is replaced by a stock character. That character is also seeded by the date: the place's stock pick if there is one, otherwise the stock draw's first one not already playing.
- A mod computer player plays on its own AI row (its mod data), with the tier's stats and rank override as before.
- The match conditions panel names a store character and shows "From the mod store" plus "Downloads from the mod store before the tier." until it's installed. There is no 3D preview yet.
- Board entries (`crates/hst-base/src/net/daily.rs`): new optional fields `k` (the player's mod id) and `q` (the partner's mod id). `Entry::char_id()` and `partner_id()` return a `CharId` (a disc number or a mod id), and `set_chars()` sets them. The old `c`/`p` numbers stay as a disc stand-in, so game versions from before still parse the slot whole. An old client that failed to parse a slot would treat it as empty and wipe others' entries on its next write. Old entries (no `k`/`q`) read as disc characters.
- The Team up lobby's team run keeps the stock draw, because the lobby's other machines may not have a mod.
- `HST_DAILY_STORE=1` beside `HST_MENU=online-daily…` shows the page with this machine's first mod character as the next tier's opponent, and a not-yet-downloaded store character on the tier after.

## Checks

- `tests_store.rs`:
  - `daily_store_same_date_same_picks`: one date gives the same picks from a fixed 40-mod catalog in any order, another date differs, all ten players are distinct, costumes are in range, and an empty catalog gives the old stock draw.
  - `daily_store_failed_fetch_falls_back_to_stock`.
  - `daily_store_catalog_of_the_listing`.
  - `daily_store_page_downloads_before_the_tier`.
  - `daily_store_download_then_roster`: queue, then page note, then no Play while downloading, then failed or installed plus Reload, then stock fallback, then the roster opens.
- `net/daily.rs`: `daily_board_old_entries_still_read`. F41-format JSON still reads, a mod entry round-trips by id, and a struct with only the old fields still parses the new JSON.
- Shots (in `context/f59/`, not committed):
  - `daily-store.png`: the Daily page with Phoebe (an installed mod character) as tier 3's opponent, in 3D.
  - `daily-store-tier4.png`: tier 4's store character, not downloaded yet.

## Not verified / not 1:1

- The Daily challenge is our own mode with no original to match, so nothing here is checked against the original game.
- A real download from the live store into the Daily was not run end to end. The tests drive the queue's outcomes. The Mods page's download and Reload are the existing, tested paths.
- Players whose store listing differs (a cached listing up to an hour old around a merge) can get different days for that hour.
- A store character not yet downloaded has no 3D preview on the panel. Its store picture isn't drawn there.

## Spec review
- Fixed: Play pressed while the store listing was still being read saved the stock draw for the day. The tier now waits until the listing is in.
- Kept on purpose: the Team up lobby stays on the stock draw (other machines may lack a mod). With a catalog, the whole day is drawn from one pool, so its stock picks differ from the stock-only day. The lineup is saved, and the □ swap is refused during a download. These are needed so a run never changes under the player.
- The shot exists (`context/f59/`, not committed). It is staged with `HST_DAILY_STORE`, because the day's real draw may not include a mod.

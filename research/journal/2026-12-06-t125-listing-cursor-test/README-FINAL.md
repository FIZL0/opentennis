# T125: listing-cursor test made robust

Task T125: make `play::main_menu::mods_screen::tests::a_listing_elsewhere_keeps_the_cursor` robust. It failed under load in T60's merge gate and passed when run alone.

## Cause

The test pushed its store listing with `modstore::inject` into the store's process-wide event queue (a static `Mutex<Vec<Event>>` in `hst-base` `modstore.rs`). It then ran one `app.update()` of the mods page system, which drains that queue with `modstore::take()`.

Other tests in the same process drain the same queue without holding the PAGE lock. Notably:

- the upload test in `mods_screen.rs` polls `modstore::take()` for up to 30 s for packing outcomes;
- background store reads started by other tests.

Under a loaded gate one of those could take the injected `Listing` before `page` ran. The store then stayed `None` and the assert failed. The cause was shared state, not wall-clock time, ports or files.

## Fix

- New resource `StoreInbox(Vec<Event>)` in `crates/hst/src/play/main_menu/mods_screen.rs`. When the resource is present, `page` reads its events only from it instead of the shared queue.
- The game never inserts it, so in-game behaviour is unchanged.
- The test inserts its listing into a `StoreInbox` instead of injecting globally. No other test can steal it, and no foreign event can reach it.
- No timeout was widened.
- `modstore::inject` is now unused. It stays in `hst-base` to keep the diff local.

## Verified

- `tools/check.sh -p hst mods_screen::tests`: 30 passed.

## Not verified

- No stress run reproduced the original gate failure. The race needs the full suite under load.
- The fix removes the shared state rather than proving the race away by repetition.
- Nothing here is gameplay, so there is no comparison with the original game.

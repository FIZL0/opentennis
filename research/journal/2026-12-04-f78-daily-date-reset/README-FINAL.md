# F78 Daily challenge: date and reset time

The Daily page showed the day as `2026-12-04`. It now shows it with slashes in the player's local date order, and under
it "Resets 7:00 PM" (or `19:00` on a 24-hour locale): the local time of the next 00:00 UTC, when the daily rolls over.

- Month first: `12/04/2026` (US, PH, and others)
- Day first: `04/12/2026` (most of the world)
- Year first: `2026/12/04` (CN, JP, KR, TW, HU, LT, MN, IR, en-CA)

## Code

- `crates/hst-base/src/net/daily.rs`: `DateOrder`, `LocalStyle::of(tag)` / `LocalStyle::system()`, `slashed(day, order)`,
  `reset_time(offset, clock12)`. The style comes from the locale tag: `LC_ALL`, then `LC_TIME` on Unix, else the system
  language via `sys-locale` (already in `Cargo.lock`, now a dependency of `hst-base`; on wasm with its `js` feature, so
  the browser's language is read). No locale, `C` or `POSIX` gives US style.
- `crates/hst/src/play/main_menu/daily_challenge/draw.rs`: `day_words()` and `reset_offset()`. The offset is the zone's
  offset at the next UTC midnight itself (chrono natively, JS `Date` in the browser), so a daylight-saving change before
  the reset is counted.

The order and 12/24-hour choices come from a hand-picked region list: 12-hour for en-US, en-CA, en-AU, en-NZ, en-IN,
en-PH, en-PK and a few others (fr is never 12-hour).

## Tests

- `daily_board_local_date_and_reset` in `hst-base`: each date order, reset either side of UTC and on a half hour, the
  12 AM/PM edges, and locale tags.
- `tools/check.sh -p hst-base daily_board`: passed. Native build and wasm32 check of `hst`: clean.

## Shots

Not in git. In `context/f78/`: `wide.png` (1280x720) and `tall.png` (540x960), taken with `HST_MENU=online-daily`. Both
show `12/04/2026` in gold with "Resets 7:00 PM" under it, to the right of "Today's tiers", with no overlap. The machine
was on US Eastern, en_US.

## Not verified / not 1:1

- The Daily page is our own front-end; there is no original to compare against.
- Only the en_US machine was shot. Other locales are covered by the unit test only.
- Windows and macOS give `sys-locale` the UI language list, not the regional format setting. A player with English (US)
  as the language but UK regional format still sees month first. Only Linux's `LC_TIME` is honoured.
- The locale-to-order and 12/24-hour tables are a hand-picked list of common regions, not CLDR.

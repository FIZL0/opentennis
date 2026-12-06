# B960: The online desync check hashes the match state without writing it as text

The online desync check formatted the whole match state as text every 30 ticks. That cost about 130 µs per hashed tick
on the desktop and was a spike on phones. The check now hashes the state directly. Desync reports keep their format.

## What was asked

- The desync check from B958's journal wrote the full match state as text every 30 ticks.
- Make it cheaper by hashing the state without building the text. Keep desync reports.

## How it was measured

- Release build, this desktop:
  `cargo test --release -p hst-play online_tick_costs -- --ignored --nocapture`.
- Numbers are per hashed tick, before and after in the same run.

## Before

- Hash via the state's Debug text: 125–137 µs per hashed tick. The text is 61746 bytes.
- Writing the Debug text of `Game` alone (into a writer that drops it) was about 96–98 µs. Any hash of the text stays
  near 100 µs.
- First try: streaming the Debug text into the hasher without a String. No gain (116–156 µs), because the text arrives
  in thousands of tiny pieces. Dropped.
- bincode of the same state: 5 µs, 21902 bytes.
- No NaN appeared in the state text over 1200 ticks.

## Changes

- New `crates/hst-play/src/play/snapshot/hash.rs`: a serde serializer that feeds every value into a 64-bit hash as a
  word.
  - Integers and bools as they are.
  - Floats as bits, with every NaN as one value. The text printed all NaNs as "NaN".
  - Strings and bytes as length, then 8-byte words.
  - Option and enum case as a number.
  - A sequence's or map's length first, then an end mark.
  - MurmurHash3's finaliser at the end.
  - Fields that serde skips (`#[serde(skip)]`, `Const`'s constants, `Unsaved`) are the ones the text left out too.
- `snapshot::state_hash` hashes the Game (without cosmetics), the players' motions and the tick's pads through it.
  `state_text` still writes the same text. Both go through one helper, `with_state`.
- `rollback.rs` `save` and `netplay.rs` `gate` hash without the text. The sync test (a test knob) still keeps texts.
- Netplay's `kept` now holds each hashed tick's hash and state, not its text. `state` is `(tick, hash)`.
  - A desync report writes the bad tick's text from its kept state only when the report is filed (`with_kept`).
    `encode_kept` uses it too.
  - Report format is unchanged.
- The hash value differs from before. All machines in a match run the same build (the handshake checks it), so that is
  fine.
- `replays_a_desync` and its helpers now compare `state_hash`.
- Tests:
  - `values_hash_apart` (hash.rs).
  - `state_hash_follows_the_text`: 600 ticks. The hash changes exactly on the ticks the text does, and a restore
    brings both back.
  - `a_desync_is_saved_and_play_goes_on` now checks the report's state text at the bad tick.
- Passed: hst-play snapshot (13), netplay (49), rollback (9), `HST_NETPLAY=1` desync (2), and the ignored
  `synctest_through_a_change_of_ends` and rollback runs (3).

## After

- Hash, per hashed tick: 7 µs (was 129 in the same run).
- Whole rollback session, per tick: 358 → 344 µs.

## Not verified / not 1:1

- Not measured on a phone. No device was attached. Expected to drop by the same ratio.
- That serde and the text cover exactly the same fields is shown by the per-tick test and the matching skip lists. It
  is not proven field by field.
- Gameplay is unchanged. There is nothing to compare against the original, since online checks are a remaster
  feature.

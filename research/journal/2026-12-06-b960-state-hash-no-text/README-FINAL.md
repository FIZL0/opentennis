# B960: The online desync check no longer writes the match state as text

Every 30 ticks, online matches checked that both sides were in sync. The check built the whole match state as Debug
text (about 62 KB) and hashed it. That cost about 136 µs per hashed tick on the desktop, and a spike on phones. Found
while measuring B958. Commit 7fe3e715.

## What was asked

- B958's harness showed the desync hash as the one remaining per-tick cost that writes text.
- Make the check hash the same state without writing it out as text, and keep the text for desync reports.

## What changed

- `crates/hst-play/src/play/snapshot/hash.rs` (new): `snapshot::state_hash` feeds the same values as the text
  (Game minus constants and B744 cosmetics, players' motions, tick pads) through a serde Serializer straight into a
  64-bit hash:
  - ints and bools as words
  - floats as their bits (all NaNs alike, as the text read "NaN")
  - strings and bytes length-prefixed
  - enum and Option case numbers
  - sequence lengths, plus an end mark
- `snapshot::with_state` shares the state selection between `state_text` and `state_hash`, so both read the same fields.
- Netplay's `state` and `kept` now hold the hash, not the text. A desync report builds the bad tick's state text only
  when it is written, from the kept state (`with_kept`).
- The rollback sync test knob (`rb.sync`) still builds text. It is test-only.
- Hashes differ from older builds' hashes (a different function): a peer on an older build reads as out of sync at
  the first hash, so both machines need this build.

## How it was measured

- Command: `cargo test --release -p hst-play --lib online_tick_costs -- --ignored --nocapture`. It measures both paths
  on the same machine in one run.
- Before (main's path, fnv(state_text)): hash via text 136 µs.
- After (new): hash 8 µs.
- Text avoided: 61746 bytes per hashed tick.
- Tick 110 µs, save 10 µs, restore 8 µs (same run).

## Tests

- New `snapshot::tests::state_hash_follows_the_text`: over 600 ticks, the hash changes exactly when the text changes,
  and a restore brings both back.
- Netplay desync test now asserts the report's `state_tick` is 120 and that the `state` text starts with
  "Some(Game {".
- `tools/check.sh -p hst-play`: rollback 709 passed, snapshot 13 passed, netplay 49 passed.

## Not verified / not 1:1

- Phone timing was not measured. Desktop only. The phone spike is inferred to shrink in proportion to the desktop
  saving.
- Not a gameplay port: nothing to verify against the original game. The hash only checks two copies of this build.

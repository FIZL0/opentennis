# F151 RustSec RUSTSEC-2026-0715 (serde_bencode)

F151 clears GitHub issue #11, "RustSec: RUSTSEC-2026-0715", opened by the repo's own advisories workflow (.github/workflows/advisories.yml).

## Advisory

Checked independently against the local RustSec advisory-db (fetched 2026-12-23), not from the issue:

- RUSTSEC-2026-0715 is for crate serde_bencode: stack overflow from unbounded recursion when deserializing deeply nested bencode. Impact is denial of service.
- Patched in >= 0.2.5. 0.2.5 returns an error past 128 nesting levels.
- Cargo.lock had serde_bencode 0.2.4.

## Where it is used

`cargo tree -i serde_bencode` shows n0-mainline 0.7.1 (BitTorrent mainline DHT) as the parent. hst-base depends on it directly, and also through iroh-mainline-address-lookup 0.6.0. This is netplay peer lookup, which parses bencode from the network, so a remote peer could crash the game. The advisory applies.

## Fix

- Cargo.lock: serde_bencode 0.2.4 -> 0.2.5, with the checksum updated. Nothing else in the change.
- `cargo update -p serde_bencode` also flipped data-encoding-macro-internal's syn entry (3.0.6 -> 2.0.119). That is an unrelated resolver change, so that hunk was left out by hand. `cargo metadata --locked` accepts the lockfile.
- No new dependencies. The issue's link and advisories branch were not used.

## Tests

- tools/check.sh -p hst-base: 419 passed.

## Not verified / not 1:1

- cargo-deny and cargo-audit are not installed locally, so the advisory clearing was checked by version against the patched range. CI's advisories job re-checks on main.
- Netplay over the DHT was not exercised live. This is a lockfile-only patch bump, and the tests pass. Gameplay is unaffected.

# F113: Optional account code

An optional account code gives a player the same Daily identity and profile name on a second install. Without a code,
nothing changes.

## What landed

- `crates/hst-base/src/net/account.rs` (tests in `net/account_tests.rs`): the code has the form
  `HST-XXXX-XXXX-XXXX-XXXX`, 16 Crockford base-32 symbols (80 random bits). Typing is forgiving: any case, dashes and
  spaces optional, `HST` optional, O reads as 0, I and L as 1. The code is hashed (a SHA-256 chain of 2^14 steps,
  domain-separated) into an ed25519 key. The public half, in z-base-32 (52 characters), is the account ID. The code
  itself is kept in `account.txt` in the per-user folder (browser storage on the web build).
- `crates/hst-base/src/net/daily.rs`: with an account, a run's entry id is the account ID (plus `p` or `t` for Doubles
  and team runs, as before), then `.` and a base64url signature. The signature covers the day, the id, the name, the
  tiers, games, rating, character and partner numbers. It lives inside the id because older game versions rewrite
  slots and drop unknown fields but keep the id. On read, an entry that claims an account ID without a valid signature
  is dropped; valid entries have the signature stripped, and `#` is stripped from all names. Slot choice and
  one-entry-per-player go by the id without the signature. The board shows signed runs with a tag: `#` followed by the
  first 6 characters of the ID.
- Name across installs (`crates/hst-base/src/net.rs`): the profile's name goes on a pkarr relay record signed with the
  account's own key. This is done through the new `relay_get_at` and `relay_put_as`, refactored out of `relay_get` and
  `relay_put`. A second install that enters the code adopts the name it finds there. After that the local name is kept
  on the record, rewritten when it changes and every 45 minutes.
- Menu: the Profile pop-up (home's name chip) has an "Account code: On/Off" row between Name and More online settings.
  It opens an Account code pop-up (`crates/hst/src/play/main_menu/clubhouse/account.rs`, test
  `clubhouse/tests_account.rs`) with Make an account code and I have a code, on-screen keys or keyboard typing. With a
  code, it shows the code and the ID tag. Enter another code, and Stop using this code (which needs a second press).
  The Daily page keys "your place" and posting by the account ID when there is one.

## Decisions

- Four groups of four characters, not the three-group example in the brief. The brief also asks for about 80 bits, and
  12 symbols give only 60.
- Campaign progress and stats stay in their existing local files on each install. The profile is local; syncing them
  is the cloud-save task F114.
- The tag is 6 characters (30 bits). It is a display aid only; the signature is checked against the full ID.

## How it was checked

- Unit tests: code round trip, same code gives the same ID, signed and forged entries, slots and boards, and the
  Account code pop-up flow in the menu.
- Ignored live test `account_live_second_install`, run against the real pkarr relays on 2026-12-09. Install 1 wrote the
  name record. A second Account, made only from the typed code, found the same name and ID. Its signed run showed on
  the (test) board under that name, ID and tag. Passed.

## Not verified / not 1:1

- The name record lives on the pkarr relays and DHT, which drop records after hours to days when nobody rewrites them.
  A second install entered long after the first was last opened may find no name, and then keeps its own. F114's
  cloud save is the durable store.
- Signed entries are about 140 bytes longer, so each board slot (900 bytes) fits fewer entries.
- Shown names and mod character ids on an entry are not covered by the signature, because older versions drop them on
  rewrite.
- The pop-up was not screenshotted or tried on a phone in this run (unattended). It uses the same centred, uniformly
  scaled box as the Profile pop-up.
- Nothing here touches gameplay, so there is nothing to compare with the original game.

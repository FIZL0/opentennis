# M203: Find a lobby's live count; faces, ping and mods on lobby cards

Date: 2026-12-04. State: FINAL.

## Why

Concept K17, option A, follow-up of F77: the Find a lobby tile shows a live count, and lobby cards show who is in the
lobby, how many mods it has and how far away the host is.

## What changed

- Listing (`crates/hst-base/src/net.rs`) carries `faces` (the taken seats' disc characters in menu order, host first;
  NO_FACE for a seat still picking, a Random draw or a mod character) and `mods` (number of distinct mods: court mod,
  umpire mod, players' mod characters). Short serde names "f" and "m", left out when empty, so vanilla listings are
  byte-identical. The mDNS user data is capped at 245 bytes: if the listing doesn't fit with faces, it goes without them.
- Ping: each Find probes every listed host in the background, at most 24 per answer, and a host is probed again only
  after 90 s. The probe is a QUIC connection to the host by its endpoint id (6 s timeout), then 1.2 s to settle on a
  path, then the selected path's RTT; the connection is closed. The host drops it unseen (no lobby stream is opened).
  New event `Event::Pinged(id, ms)`; the menu keeps `View::pings`.
- Match card (`match_card.rs`, `of_listing`): taken seats show their face where known. A "N mods" line sits under the
  kind when the lobby has mods. The Host box reads "Kaito · 35 ms" once measured, just the name before that.
  Join by code's found card gets the same. `previews.rs` reads the faces on the Find a lobby and Join by code pages
  (`find_page::faces`).
- Find a lobby tile (new `clubhouse/lobby_count.rs`): while Online is on and the Clubhouse is up, a lobby search runs
  at once and then every 30 s, one at a time; a search with no answer after 60 s counts as over. Its answers don't
  touch the Find page's list or messages. The tile reads "Looking for open lobbies..." until the first answer, then
  "N open now" or "No open lobbies right now". It counts only lobbies that can be joined (this build, a free seat).
  Online off drops the count. The hook is one call per frame in `step_sys.rs`; `heard` in `online.rs` passes the
  count's events to it first.
- Sample screen `HST_MENU=lobbies-more` shows faces, mods and pings.

## Decisions

- Only joinable lobbies are counted. The concept's "3 open now" could include full ones.
- Turning Online on now starts the network for the count. Before, it started only when an online page opened.
- Faces of all taken seats are shown, not just the host's, as the concept's cards show.
- Set length on the card is not added (not asked in M203).

## Tests

- `tools/check.sh -p hst main_menu`: 610 passed.
- `tools/check.sh -p hst online`: 121 passed.
- `tools/check.sh -p hst-base net`: 68 passed, including the new `a_listing_has_faces_and_mods`.
- New tests: `the_count_searches_counts_and_goes_with_online`, `a_page_takes_over_the_search`,
  `a_lobby_card_has_faces_mods_and_ping`.
- `cargo clippy`: clean.
- `tools/webcheck.sh`: clean.

Screenshots: none taken.

## Not verified / not 1:1

- Not tested live online. No real host was pinged. The ping's probe and the count's search ran only in unit tests and
  on sample screens.
- The ping is the RTT on the path chosen 1.2 s after connecting. That is often still the relay before a direct path is
  found, so it can read higher than play.
- A browser host (listed by code only) can't be reached by id, so its card shows no ping.
- A mod character's face isn't shown on the card (the finder may not have the mod).
- The lobby card shows no set length (the concept's middle line). Not part of M203.
- Online on with the Clubhouse up searches every 30 s, and each search probes hosts not probed in the last 90 s.

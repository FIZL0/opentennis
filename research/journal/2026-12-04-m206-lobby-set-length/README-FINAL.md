# M206 Lobby match cards show the lobby's set length

Task: lobby match cards show the lobby's set length (Best of 3, 4 games) in the middle, as concept K17 draws it.
The listing has to carry sets and games within mDNS's 245 bytes.

## What changed

- `crates/hst-base/src/net.rs` (`Listing`): two new fields.
  - `sets`: the host room's sets choice (`Room::sets`), the menu's index into 1/3/5 sets.
  - `games`: games in a set.
  - Serialized short as `"s"` and `"g"`, omitted when 0.
  - `games` 0 means the listing doesn't say (a listing from an older build).
- `lan_data` (mDNS user data, at most 245 bytes) now tries three forms in order: full, then without faces, then without faces and set length. Faces go first, then the length. The lobby is always listed.
- `crates/hst/src/play/main_menu/match_card.rs` (`listed_length`): a second middle line under the kind (Doubles/Singles) and above "1 of 4 in" and the mods line. It reads "Best of 3, 4 games" or "1 set, 6 games". It shows nothing when the listing has no length.
- `crates/hst/src/play/main_menu/online.rs` (`sample`): the sample lobbies used by the `HST_MENU=lobbies` shots got lengths, so shots show the line.

## Tests

- `a_listing_has_its_set_length` (hst-base): the longest name (24 emoji) plus a long rc build id with 9 mods keeps the length. Build ids of 0 to 60 characters never keep faces at the length's cost. A 60-char build drops the length but still lists.
- `a_lobby_card_has_its_set_length` (hst): the card shows the line.

## Checked

- Shot of `HST_MENU=lobbies` at 16:9 (`context/m206/lobbies2.png`, not in git): the line fits on all three cards.

## Not verified / not 1:1

- The brief's "Best of 3 · 4 games" uses a middle dot, but the menu font has no middle dot glyph. It drew as a blank gap. The line uses a comma instead, as the Continue page's cards already do ("Best of 3, 4 games"). Follow-up filed for the Host box's "Kaito  35 ms" gap.
- The concept K17 page needs a login, so the line's placement follows the card's own doc (set length between the sides). It was not compared against the concept image.
- This is front-end, so no 1:1 match with the original game is needed.

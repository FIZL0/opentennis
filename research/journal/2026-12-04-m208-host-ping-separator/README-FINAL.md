# M208: the lobby card's Host box separates the ping with a comma

Task: the lobby card's Host box showed "Kaito  35 ms", with a blank gap where the separator should be. The menu
font has no middle dot glyph, so the dot drew as nothing.

## What changed

- `crates/hst/src/play/main_menu/match_card.rs` (`host_fact`): the separator is now a comma, giving "Kaito, 35 ms".
  This matches the set-length line M206 already uses ("Best of 3, 4 games").
- Test `a_lobby_card_has_faces_mods_and_ping` (M203) now expects "Kaito, 35 ms" and passes.

## Why a comma

The font comes from the disc, and other screens already replace the dot. Adding a glyph would have meant touching
the font, so the comma was the smaller change.

## Not verified / not 1:1

- Front-end text is ours to design (PLAN.md), so no comparison with the original is needed.
- Not checked on screen with a live lobby, only by the unit test. A ping needs a second online peer.

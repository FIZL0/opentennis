# B829 — Guests see the host's Who's playing? before the draw

## What changed

- Before, a guest on an online Tournament lobby's Who's playing? page saw only the people in the lobby (B825). Now they see the host's page as the host has it: the names the host typed, the draw size and the courts.
- New lobby field `Room::setup` in `crates/hst-base/src/net.rs`: the host's Who's playing? as text (the menu's Entry as JSON), set with a new command `Cmd::CupSetup`. It only rides on a Tournament lobby, is cleared when the lobby leaves Tournament or goes to Team up, and unlike the drawn cup text (`Room::cup`) it does not close the lobby to joins. Setting it doesn't clear who's ready or bump the line-up version.
- `crates/hst/src/play/main_menu/online/cup.rs`: the host sends its page each frame while it differs from the lobby's copy (`cup_setup_wire`), and an empty one once the page no longer stands for the lobby (after the draw or leaving), so a guest who joins later never sees an old list. The guest reads it (`setup_entry`: a valid draw size, no more lines than it, names cleaned as typed ones are), else falls back to the lobby's people as before.
- `crates/hst/src/play/main_menu/tour_screen.rs`: a guest's page adds Draw Size and Courts rows above the names (a guest's list never scrolls, so below a 16-line draw they would be off screen; the spec review caught this), drawn read-only (label and value, no arrows, no tap targets). The guest side-panel text now reads "This is the host's list and rules, as they set them. ..." (the longer wording got cut off at 4:3).
- The HST_MENU shot `tour-online-guest` now carries the host's page, so it shows the typed name "Grandpa".

## Checks

- New test `guests_see_the_hosts_setup_before_the_draw` (`online/cup.rs`): the typed name, draw size and court reach the guest; the lobby stays joinable; not resent once the lobby has it; an unreadable copy falls back to lobby people; cleared after the draw; the guest page draws at 4:3 and wide.
- New test `cup_setup_rides_on_a_tournament_lobby` (`net.rs`).
- `tools/check.sh -p hst main_menu`: 505 pass. `-p hst-base` with the tour and cup_setup filters pass.
- Shots at 1280×720 and 960×720 are in `context/b829/` (not committed): names including the typed one, Draw Size 4, Courts "Random each round", read-only.

## Not verified / not 1:1

- Not tried live between two machines. Only the two-menu tests and the net Room unit test cover it. The new command's network path is the same broadcast as the other lobby commands, but there is no end-to-end net test.
- Courts shows the court's short name from the guest's own court list. With a court mod the host has and the guest doesn't, the name may differ. The menu is ours to design; no original equivalent exists.
- The other rules rows (Final On, Sets, Games, Computer Matches) are not shown to guests. The task asked only for Draw Size and Courts.
- The host resends its page every frame until its own lobby echoes it (a frame or two). Harmless, but not rate-limited.

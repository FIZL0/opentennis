# B914: a kept lobby survives a local match (2026-12-04)

Problem: with an online lobby kept open (B908's Keep open), starting a local match (exhibition etc.) switched the app's
mode. A mode switch removes the menu's resources, the network among them. Back on the menu, the menu's poll saw no
network and dropped the kept lobby. The network thread ended with it, so the lobby really closed for everyone.

## Change
- `crates/hst/src/play/main_menu/online/kept.rs`: new `HeldNet` and `local_back`. When a local match starts with a
  lobby kept, the network is taken out of the menu's world and held. The match's way back to the menu puts it back
  before the menu is built. With no lobby kept nothing changes: the network goes with the menu as before.
- `crates/hst/src/play/main_menu/step_sys.rs`: the local match's way back to the menu is built through `local_back`
  (one line). The brief named `crates/hst/src/play/step_sys.rs`; the real file is under `main_menu/`.

## Tests
- New `a_kept_lobby_keeps_its_network_through_a_local_match` in `kept/net_tests.rs`. It runs the game's real mode
  switch: menu, then match, then quit, then menu, with a hosting network.
  - With the hold switched off (main's behaviour) it fails: "the kept lobby's network was dropped by the local match".
  - With the fix it passes. The network back on the menu still has the lobby's events (same network).
  - It also checks that a network with no lobby kept still goes with the menu, and (after review) runs the menu's
    real poll on the way back: the lobby is still kept, so its code and seats show as they were.
- hst online tests: 141 pass.

## Not verified / not 1:1
- Not run in the real game with menus and a second player (the check: Keep open, play a local exhibition, open
  Match: same code). The test covers the network surviving, and the menu's poll only drops a kept lobby when the
  network is missing.
- Nothing to match against the original: online is ours.
- While the player plays the local match, the lobby stays open and others can still join it. If the host starts the
  lobby's match meanwhile (a guest machine away in a local match), that start is only read after the local match
  ends. B908's kept lobby already behaves this way on other menus. Filed as B916. The network thread keeps the
  lobby's connections up meanwhile; only the menu's reading of its events waits.

## Review
- Missing (fixed): the test didn't run the menu's poll after the match; it does now and checks the lobby is kept.
- Wrong?: events wait unread during the local match: filed B916 (a host's Start reaching an away guest).

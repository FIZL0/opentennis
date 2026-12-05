# B922 — guests hear when the host steps away from its kept lobby

**Problem.** B919 marks the host as stepped away (peer "host" in the room's stepped-away set) when it keeps its lobby
open and goes to other menus or a local match. With the host marked, the match does not start when the guests all
ready, so guests see Ready do nothing. Only the host's own menu showed the stepped-away notes, so a guest's Ready
looked broken.

**Reproduced.** Yes. The new test `a_guest_hears_the_host_step_away_and_back`
(`crates/hst/src/play/main_menu/online/kept_tests.rs`) failed on main's code: the guest's status stayed `""` instead of
the note.

**Fix.** `host_away_note` in `crates/hst/src/play/main_menu/online/kept.rs`, called from the guest's Room event in
`crates/hst/src/play/main_menu/online/events.rs`:
- when the host's mark appears: "<host name> stepped away from the lobby: the match starts once they're back."
- when it goes: "<host name> is back in the lobby."

The name comes from the room's names ("The host" if missing). Other guests stepping away still give a guest no note
(that is the host's business). The test passes after the fix; `tools/check.sh -p hst online` passes.

**Not verified / not 1:1.** The online lobby is our own addition, so there is no original to compare against. Not tried
over a real two-machine network: only through the menu's event handling in unit tests.

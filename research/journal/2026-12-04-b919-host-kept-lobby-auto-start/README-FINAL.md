# B919: a host away from its own kept lobby holds the guests' auto start (2026-12-04)

## Problem
A host keeps its own online lobby open (B908 "Keep open") and plays a local match. The guests all press Ready, and
the countdown and the match still start without the host. B916's stepped-away list covered guests only, so nothing
held the auto start for the host. The room's "everyone ready" check skips the host's seats, and the host's menu sent
nothing on Keep open.

## Reproduced
Yes. A new network test, `crates/hst-base/src/net/host_stepped_away_tests.rs` (`guests_ready_wait_for_the_host_stepped_away`),
sets up a host lobby and one guest over a local connection. The host's network side gets the stepped-away command, the
guest readies, and the test checks that no countdown or match starts within 1.5 s.

On main's code it failed: "the guests' ready started the countdown with the host away". Main's host loop ignores the
command, and the auto start does not look at the stepped-away list. Log of that run: `context/b919/run1/before.log`
(scratch, not in git).

## Decision
Make the host's own "away" count like a guest's, in the same list, and hold the auto start while anyone is on it.

- The host's menu (`kept.rs`): Keep open now sends stepped-away for the host too. Opening the kept lobby again sends back.
  Before, only a guest did.
- The host's network loop (`thread.rs`): handles the host's own stepped-away command. It puts "host" in the room's
  stepped-away list, stops a start under way (countdown, held start, last round trip), and tells the guests. Back
  removes it.
- The auto start (everyone ready → countdown) also needs nobody stepped away. Back in the lobby with everyone still
  ready, the countdown starts by itself, as before.
- The host's own mark is left out of the host's menu notes ("X stepped away" / "X is back") and out of its Start check,
  which only name guests. The host's back message is read before any Start it presses, so its own mark cannot hold
  its Start.

## Result
The same test passes. When the host is back, the countdown starts by itself and the match starts on the guest.
Log: `context/b919/run1/after.log` (scratch, not in git).

Checks:
- Menu tests (`kept_tests.rs`): new `the_host_says_it_stepped_away_and_back`. Three older kept tests now expect the
  host's stepped-away and back messages instead of nothing.
- hst `kept`: 17 passed.
- hst `online`: 156 passed.
- hst-base `stepped_away` (both tests): passed.

## Not verified / not 1:1
- Not tried live with two machines. Checked only by the in-process two-peer network test and the menu tests.
- Guests get no message that the host stepped away (only the host's menu shows stepped-away notes, B916). Their Ready
  seems to do nothing until the host is back.
- The online lobby is our own front-end with no original equivalent, so no PINE or oracle proof applies.
- Guests' status line for the host stepped away filed as B922.

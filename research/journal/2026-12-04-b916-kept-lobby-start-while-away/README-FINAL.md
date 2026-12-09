# B916: host's Start while a guest is away from a kept lobby (2026-12-04)

## Problem
A guest kept an online lobby open (B908 "Keep open") and went to play a local match. The host pressed Start. The guest's
machine only read the start after its local match ended: the network thread keeps the connection, but the menu does not
read it during a local match. So the host's match started without the guest really there.

Task asked: decide between refusing Start while a guest is away, or telling the host the guest is busy.

## Decision
Both, as one mechanism.

- The guest's machine tells the host when it steps away from a kept lobby and when it comes back.
- The host's network side keeps a list of guests who "stepped away" in the room. New room field `stepped_away`; new
  messages `Msg::SteppedAway` / `Cmd::SteppedAway`. (Named so because `Msg::Away` already means a peer gone silent
  mid-match.)
- While anyone is on that list:
  - the host's Start is refused, on the network side and on the host's menu, with the status
    "<name> stepped away from the lobby: Start once they're back.";
  - a countdown already running stops when a guest steps away;
  - the guest is taken out of the ready list.
- The host's lobby status reads "<name> stepped away from the lobby." and "<name> is back in the lobby."
- A guest leaving or reconnecting is removed from the list. A start under way (countdown or last round trip) stops when a guest steps away.

## Reproduced
Yes. A new network test (`crates/hst-base/src/net/stepped_away_tests.rs`) was first written with only what the guest's
menu sent on main (un-ready). On main's code it failed: "the host's Start began the match with the guest away".

After the change the test passes: the guest sends stepped-away, the host's Start is refused for 1.6 s with no match on
either machine, a running countdown stops, and when the guest is back, Start starts the match on both.

Menu tests in `kept_tests.rs`: a guest's Keep open sends stepped-away, and opening the lobby again sends back. The
host's Start waits and names who.

Checks: `tools/check.sh` hst-base `net::` 77 passed; hst online 143 passed.

## Not verified / not 1:1
- Not tried live with two machines. PCSX2 is not involved, and the online lobby is ours, not in the original game. It is
  checked by the in-process two-peer network test only.
- Stepping away during the last round trip before a match (after the countdown) stops that start too; only a Start
  already sent out (in flight when the guest steps away) still reaches the guest late. Not reproducible in the test.
- The lobby screen draws no marker on the stepped-away guest's card. Only the status line says it.
- A host who keeps its own lobby open (stepped away) is not covered. Guests all readying can still auto-start the
  countdown while the host is away. Filed as follow-up B919.

Online lobby behaviour is our own front-end with no original equivalent, so no PINE or oracle proof applies.

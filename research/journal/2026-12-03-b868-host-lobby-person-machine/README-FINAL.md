# B868 Online cup: the host's lobby person is always on the host's machine

## Problem (B866 review)
On the online cup's Who's playing? page, the host's own lobby person was stored with an empty machine when the page
was built from the lobby (Start's page, a guest's copy), but with the "host" machine when the page followed the
lobby. So whether the host's line had a remove x depended on which path made the page. The follow could also miss
the empty-machine entry and add the host a second time.

## Fix
`crates/hst/src/play/main_menu/online/cup.rs`: the lobby's people list now keeps the host on the "host" machine, as
the follow and the host's own pick page already did. The follow's conversion was dropped. The host's line never has
a remove x on any path; typed names stay on the empty machine.

Cup match seating and the Draw already treat "" and "host" as the same machine, so nothing else changes.

## Test
- `the_hosts_lobby_person_is_on_the_hosts_machine_on_every_path` (cup.rs), plus `setup_takes_the_lobby` updated.
- `tools/check.sh -p hst cup` (32 tests) and `tools/check.sh -p hst tour` (43 tests) pass.

## Not verified / not 1:1
none — front-end/online menu behaviour, ours to design (no original equivalent).

# B947: no serve line by default

Local match setup showed "1P serves" (or another drawn player) on the confirm strip's Offbeat Rules cell, even though no First serve rule had been chosen. Wanted: show the server only when the player picked a First serve rule other than the default.

## Reproduced

New test `default_setup_shows_no_serve_line` in `crates/hst/src/play/main_menu/first_serve.rs` failed on main's code. With a person on each side (default = Random draw), `first_server_note()` returned `Some("1P serves")`.

## Cause

The note was shown when the rule was set, or when the shown choice was Random. Random is the default whenever both sides have a person, so the default setup showed a server.

## Fix

The note now shows only when First serve differs from its default (`first_serve_set()`). The existing B818 test is updated: Random by default with a person on each side now has no note. The Rules cell reads "None on" in the default setup.

The match's actual server (Random draw / 1P) is unchanged. Only the text changed.

## Check

- `tools/check.sh -p hst main_menu`: 699 tests passed, including the new test (singles and doubles, vs computer and vs person, 16 dice values).

## Not verified / not 1:1

None. Front-end menu text is ours to design. It was not checked by eye in a running build; the unit test covers it only.

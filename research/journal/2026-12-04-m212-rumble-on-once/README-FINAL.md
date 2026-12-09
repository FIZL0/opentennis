# M212 — Match Rumble on once for existing players

Settings saved before M211 wrote `match_rumble = off` because Off was then the default. Settings now writes a
`match_rumble_default = on` line with every save (`crates/hst/src/play/main_menu/rumble_default.rs`). A file without
that line predates it, so its Match Rumble loads On. The next save writes the line, and from then on a saved Off stays
Off.

Check: `rumble_default::tests::old_off_turns_on_once`. An old `match_rumble = off` file loads On. Turning it off and
saving reloads Off, and that file round-trips. `tools/check.sh -p hst main_menu`: 656 passed.

Edge case: settings.txt files written by a build between M211 and M212 have no mark either, so a player who turned
Match Rumble off in that short window gets it turned On once more.

## Not verified / not 1:1

- Front-end setting only. There is nothing in the original to check it against (menus are ours, PLAN.md).

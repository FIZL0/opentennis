# F40: CPU overrides (a challenge gives a computer opponent its own stats and skill level)

A challenge can give a computer opponent its own stats and skill level on top of a stock costume, for example base
Ashley with different stats playing at Master level. This is an addition of ours; the original game has no such thing.

## What landed

- **Match flag**: `--cpu-overrides o0,o1,o2,o3`, one entry per match slot. Each entry is `<stats>:<rank>`, and either part
  may be empty; an empty entry means no override.
  - Stats are the character select's five grades (Serve, Stroke, Volley, Impact, Footwork) as letters F..A or S: one
    letter applies to all five, or give five letters.
  - Rank is the AI rank number from the disc's AI table (Lv 5 is 0, Master is 10).
- **Code**: new module `crates/hst-play/src/play/cpu_override.rs` (`Override`, `parse`, `flag`, `row_at`, `apply`). The
  overrides ride in the Challenge flags (`challenge_setup::Flags::cpus`, a serde default), so they reach the match,
  netplay snapshots and Save-and-Quit through the existing wiring. `crates/hst/src/main.rs` skips the flag in its parser.
  Match setup calls `cpu_override::apply` after the players load and before the rules are built and the opening
  formations are set.
- **Stats**: the player's own stats row (a mod's own row in its slot) is graded exactly as the Everyone's stats offbeat
  rule grades it (`grades::graded_row`, M147). The graded row then feeds run, stamina, aim, power, shot timing and serve.
- **Skill level**: the player's AI row is replaced by the row at that rank in the match's half of the AI table (singles
  or doubles). The character's own rows come first (any costume block); if it has none at that rank, the nearest rank's
  row is used, the character's own first, then the lowest row.
- **Menu side**: `challenge::Cpu` has a new `over: Override` field, set to none at every existing construction (the disc
  table, online team-up). `challenge_match::challenge_rules` emits `--cpu-overrides` in the computer players' slots (1 and
  3) when any has one, and drops a stale one. F41 (daily challenge) is the first to set them.
- **Stock data untouched**: the override lands on the match's own copy. With no override the flag is left out, setup
  returns early, and the match plays as before.
- **Character data**: the task's file list named `crates/hst-base/src/character.rs`, but it needed no change. Character
  stats live in the TParam rows read in hst-play, not in the character's model data.

## Tests

- `cpu_override_flag`, `cpu_override_row_at` (hst-play).
- `cpu_override_reaches_the_match` (hst-play): an overridden slot 1 plays the graded row's stats, aim and power and an AI
  row at the given rank; the other slots and stock rows are unchanged; the singles half is covered too.
- `challenge_setup_cpu_overrides` (hst): the flag lands in the right slot, a stale one is replaced, and no override
  leaves the flag out.
- hst-play replay tests (12) and bot tests (11) pass, and the challenge tests pass.

## Not verified / not 1:1

- CPU overrides are an addition with no counterpart in the original, so there is nothing to verify against it. With no
  override the match is unchanged (the replay tests pass).
- If Everyone's stats is on in the same match, it grades every player afterwards and wins over the override's stats.
- A rank picked from another character's row also brings that row's play style and doubles formation.
- Online team-up does not carry overrides over the wire yet; every team-up computer player has none. F41 will need that.

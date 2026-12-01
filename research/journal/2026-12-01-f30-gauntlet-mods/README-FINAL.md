# F30 Gauntlet allows mod characters

## What changed

- The Gauntlet ladder includes this machine's installed mod characters as computer opponents. Each mod costume sits on the rung of the rank its AI row gives for that costume (same rank lookup as a disc character's costume, using the mod's `ai_row`: the row the match actually plays it on, not its body donor). Mods only join existing rungs, since their AI rows are disc rows, so the rung count is unchanged.
- Left out of the ladder: costume packs (`costume_of`, which are a disc character's costumes), joke characters (Random leaves them out too), costumes that failed to load, and online-received mods. Team-up ladders and selects (online F34) stay disc-only, because other machines in the lobby may not have the mod.
- The Gauntlet character select no longer greys out mod characters. Picking one starts the run on it, Play between rungs reopens the select on it, and the match launches it with `--slot-mod` like any mod pick (same code paths, its own data).
- The run's characters are kept as a new `gauntlet::Char` (disc number, or the mod's id string), serialized untagged. Runs saved before this still read (bare numbers), and mod runs are saved by id rather than menu index.
- A saved run whose mod character was removed still loads. On opening Gauntlet (and on Play), the removed character falls back to a disc character drawn from the run's seed on costume 0 (the select opens on it so you can change it). A removed next opponent is drawn again from the current ladder. Past wins against it are named "Removed character".
- A mod still installed whose saved costume is gone (an update with fewer costumes, or it fails to load) also loads: your costume falls back to its first, and the opponent is drawn again. Seating a run's pick clamps the costume to the character's count.
- You and the opponent on the same mod in the same costume: yours moves to the mod's next costume, as a disc character's does.
- Ladder page cards show a mod opponent's own model, name and grades (new `clubhouse::big_card_named`).
- New shot samples: `HST_MENU=gauntlet-roster-mods` (1P on the first mod) and `HST_MENU=gauntlet-ladder-mods` (next opponent is a mod).

## Verified

- Tests in `crates/hst/src/play/main_menu/gauntlet/tests_mods.rs`: the ladder has a mod at its AI row's rank per costume (and not at its donor's rank); joke, pack and broken costumes are excluded; the team ladder is disc-only. The select doesn't grey a mod; the run and launch args carry it (`--slot-mod`). A mod opponent launches as itself. Old saved JSON reads; a mod run round-trips by id; with the mod removed the run opens, plays on, and names it "Removed character".
- All main_menu tests pass (404), clippy clean.
- Shots (in `context/f30/`, not committed): `gauntlet-roster`, `gauntlet-roster-mods` (1P on a mod, mod tiles not greyed), `gauntlet-ladder-mods` (a mod opponent "Wendy", COM - Hopeful, with its model and grades).

## Not verified / not 1:1

- Gauntlet is our own mode (front-end, not in the original game), so there is nothing to match against the original.
- No real match was played against a mod opponent in this task. The launch arguments are tested to be the same `--slot-mod` path every mod pick uses.
- Random on the Gauntlet select still draws only disc characters, and joke characters can be picked but are never drawn as opponents (as Random leaves them out).
- Follow-up B812: the select's COM rank line for a mod computer player uses the body donor instead of `ai_row` (roster card). Outside this task.

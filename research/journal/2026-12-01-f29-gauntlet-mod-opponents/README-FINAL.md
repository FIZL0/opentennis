# F29 Gauntlet: mod characters as opponents

**Result: the Gauntlet's ladder can now take mod characters, as a player's choice.** F30 put them on the ladder always;
F29 makes it a choice, default Off.

## What changed

- Local Setup page: a new strip cell "MOD OPPONENTS" (On/Off, default Off) at the end, after Offbeat Rules. It shows
  only when a mod character the ladder could take is installed. ✕ and ←→ toggle it like the other strip cells.
- The choice is stored in the run's rules (`RunRules.mods`, saved with the run). Every rung and a resumed run use the
  run's own choice. The Setup page's choice only matters when a new run starts.
- Off: the ladder is disc characters only. Team-up (online lobby) runs stay disc-only, as before.
- Ranks don't change. A mod's AI row is one of the disc's rows, so each win still makes the run harder.
- Six strip cells need about 150 px each on one line. Otherwise the strip wraps to two lines of three. At 16:9 the
  sixth cell had cut "No handicap" to "No hand…" before this.

## Tests

- `gauntlet/tests_mod_foes.rs`: with the option On, 40 seeded runs from the bottom rung to the top meet the mod
  character at least once between them, every time at the rung `com_rank` gives its AI row and costume. Off: only disc characters. A run keeps its own
  choice. No cell appears with no mods installed.
- F28's `tests_rules` walk and F30's `tests_mods` updated; `menu_with_mods` turns the option on.
- Screenshots at 1280×720, 800×600 and 1600×600 are in `context/f29/` (scratch, not committed).

## Not verified / not 1:1

- The Gauntlet is our own mode (front-end, not in the original game), so there is nothing to compare against the
  original.
- Runs kept from before F29 (mod characters were always on the ladder then) read Mod opponents as On, so they carry on
  as they were; a new run saved with it Off writes it out (`RunRules::kept`, tested in `tests_mod_foes.rs`).
- The character select's strip (the run's rules over the roster) doesn't list Mod opponents: it already has its six
  cells, and the opponents themselves show the choice.
- Team-up (online lobby) runs have no Mod opponents cell: the other machines in the lobby may not have the mods.
- Not played through in a real match on screen. Covered by unit tests and screenshots only.

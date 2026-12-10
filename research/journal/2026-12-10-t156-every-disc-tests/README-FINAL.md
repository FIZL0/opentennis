# T156: every disc test runs on every disc

## What changed
- `hst_data::fixture::discs()` returns each disc present: US (the usual fixture ISO), European `fixtures/discs/SCES-54535.iso` and Japanese `fixtures/discs/SCPS-15113.iso`, each with its `Release`. A missing European or Japanese disc is skipped with a printed line. A missing US disc goes through the usual `skip` (which fails under HST_REQUIRE_DISC). `Disc::iso()` opens it; for US it goes through `fixture::iso()`, so HST_DISC_EU still works.
- Disc tests in hst-data, hst-sim and hst-oracle loop over it. Where the releases really differ, each test has a per-release `match` table. Examples:
  - Japanese court weather odds and ladder grades.
  - European pack size.
  - European 50 Hz live ball, tosses, serve walk, run speed, match flow and intro ticks (built with `Build::Europe`).
  - Japanese ball speed, timing tables and CPU reactions.
- Per-release copies folded in and deleted:
  - hst-sim/tests/europe.rs went into live.rs, serve.rs, motion.rs (plus a new `motion_lengths_match_the_program`), player.rs, score.rs and rng.rs.
  - hst-oracle/tests/japan.rs went into npc.rs `ball_speed`, new aim.rs and timing.rs (they had no US oracle counterpart), and hst-sim ai.rs and timing.rs. hst-oracle/tests/common/mod.rs holds the shared disc loop.
  - hst-data/tests/releases.rs became hst-data/tests/tables.rs (per-release table differences, file aliases, the European disc playing with the US disc lent). Its pack check was folded into pack.rs.
- New hst/src/play/main_menu/tests/release_setup.rs: menu picks for singles (Ashley vs Will, court 5) and doubles (Kaito with partner Big Chief vs Kent and Will, court 10) go through the menu's launch flags into match setup on each disc. The tests check the characters in match order (partner as match player 2), the court and the rules build.

## How it was checked
With all three discs present, `tools/check.sh -p hst-data`, `-p hst-sim`, `-p hst-oracle` and `cargo test -p hst release_setup` pass. With a disc missing, `discs()` just leaves it out, so a US-only machine runs what it ran before.

## Not verified / not 1:1
- Recordings exist only for the US game, plus a few for Europe and Japan. A test whose data differs on a release with no recording of its own skips that disc with a printed reason, rather than guessing a value:
  - Japanese disc: AI tuning (table_equals_ram, timing_errors, guesses, aims, singles_aims), court and gallery sound banks, weather schedule draws, live ball, motion lengths, match flow, reach stats, two singles serve tests, impacts.
  - European and Japanese discs: hst-data sound key-on states and player voice shouts.
  - European disc: the three oracle tests, because the European program has no oracle routines listed.
- On the European disc, cutaway_s05 replays every shot but 0x0d, which the European program retimes for 50 Hz. The serve-walk motion check is US-only: one European frame picks motion 0x22 where the port picks 0x21. The run-speed recording also has 481 motion and 3 move mismatches on Europe; only speed is checked, and the mismatches are not investigated.
- hst-sim ai_rally.rs checks that AIParam.csv is byte-identical on the US and European discs, then runs its 16 tests once rather than once per disc.
- The release_setup tests take about 26 s with three discs. Each match setup in a debug build is slow, which puts them over the ~10 s guideline.
- release_setup checks partner placement by match player order only. A player's end is private in hst-play; B1097's doubles line-up test checks the ends.
- Doc comments in crates/hst-data/src/exe.rs (lines 9 and 177) still name tests/releases.rs (outside this task's files).
- Unit tests inside crate src/ (not tests/) were not looped.

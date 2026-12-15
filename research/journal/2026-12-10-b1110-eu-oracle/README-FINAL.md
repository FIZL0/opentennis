# B1110: European oracle tests

Task: put the European program's routines in the oracle so hst-oracle's common/mod.rs, aim.rs and timing.rs run on it (follow-up of T159).

## Before (reproduced)

On main, `cargo test -p hst-oracle --test aim --test timing -- --nocapture` printed "skipped on SCES-54535 Europe 1.00: its aim routine isn't in the oracle" and "... its timing-table setup isn't in the oracle". common::match_ram returned None for Europe. Output kept in context/b1110/run1/before.txt (scratch).

## What changed

- common/mod.rs: match_ram gives the European release a RAM image too: fixtures/m169/eu-bot-late_ee.bin (EE memory of the European bot match state from M169, on fixtures/discs/SCES-54535.iso). The Japanese and European images share one loader (release_ram), which checks the image's GAME overlay against the disc's (the European overlay loads at 0x337a00).
- research/oracle.txt: eu_aim_from 360fd0, eu_timing_tables 366020, eu_toss1_timing_tables 366310, eu_toss2_timing_tables 366670, eu_memset 11e4e0.
- aim.rs: the per-release player fields and globals are a table (JP_FIELDS, EU_FIELDS). Europe runs eu_aim_from against shot::aim_from / aim with Build::Europe over the same 20k inputs as the Japanese test. It asserts the Japanese rules miss it often (the Japanese run asserts the US rules do, as before).
- timing.rs: Europe has three setups (rally, then one per toss; each toss setup reads the rally table). A separate function, timing_tables_by_toss_on, runs all three per case and compares grades, length and depth bias with swing::timing and serve::timing for both tosses, over the disc's 14 TParam rows (cells 30/31 and 32/33 for the tosses) and 10k random counts. It also asserts the toss tables often take the rally table's first frames (5950 of ~20k), so that rule is covered.
- New known-good hashes: tests/known/aim_from-SCES-54535_Europe_1_00.hash and tests/known/timing_tables-SCES-54535_Europe_1_00.hash. The Japanese hashes are unchanged.

## How the routines were found

The M169 function match (context/m169/match.tsv, US to EU, masked instruction hash) pairs the US aim-from-base routine 0x34c250 with EU 0x360fd0, the US rally timing setup 0x3512a0 with EU 0x366020, and the two US toss setups 0x351590 and 0x3518f0 with EU 0x366310 and 0x366670 (told apart by the table offsets they write).

The US caller of the aim (rally aim, 0x34ccf0) shows the argument order: f12 width, f13 half, a0 out, a1 player, a2 base, a3 stick, t0 deep button, t1 drop. This is the same as the Japanese routine.

The EU routines are the US ones with only globals moved, so the player record is the US layout:

- end 0x12b0, control 0x1304 (stroke, volley, serve), body 0x1310, rising 0x1318, under 0x13b4, last shot 0x1400, branch 0x3ec1, nudge 0x3ed4, held 0x3edc, kind 0x3ee4, from 0x3ef0, height 0x3f44, flags 0x3f50, offset 0x3fa0
- player count 0x437e24, shots this rally 0x437ee0

Timing:

- counts: rally 0x131c, toss 1 0x1334, toss 2 0x134c (after, then before 12 bytes on)
- tables (grades/length/bias): rally 0x1510/0x154c/0x1420, toss 1 0x1644/0x1680/0x1554, toss 2 0x1774/0x17b0/0x1684

## After

HST_FULL_TESTS=1 (the full comparison against the original routines):

- Europe aim is bit-exact on 20000 aims, including nudge and held depth (2469 smashes in the 6.4..11.885 band, 2187 off incoming slices, 5772 nudged, 2183 held). The Japanese rules miss 2722.
- Europe timing tables are equal on all 10014 cases.
- US is still skipped (no routine in the oracle, as before). Japan is unchanged.

`tools/check.sh -p hst-oracle`: 33 tests passed. Output in context/b1110/run1/after.txt (scratch).

## Not verified / not 1:1

- The memset the timing setups call is stubbed, as in the Japanese test (the interpreter lacks pcpyh). The tables are zeroed by the test instead.
- Which toss (strong/weak) each EU toss setup is was not determined. The test feeds each its own counts, so it doesn't depend on it.
- npc.rs ball_speed still has no European km/h routine in the oracle (not asked). It says "skipped" for Europe before loading the RAM image, as it did before.
- The US aim and timing setups are still not in the oracle (not asked; the US routines are proven against recordings).

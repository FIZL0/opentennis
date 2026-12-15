# B1111 Sound state fixtures: European start and Japanese match banks

## Bug

T159 dropped two save states from `crates/hst-data/tests/sound.rs`
(`key_ons_pitch_and_voices_match_save_states`) because `research/tools/fixture_spu.py`
could not name the bank of some of their key-ons.

Reproduced: with `m169/spu_eu_start.csv` and `m163a1a/spu_jp_match.csv` added to the
test, it panicked:

```
m169/spu_eu_start.csv: no bank tone for ["tone", "47", "33023", "40928", "345408", "622917696"]
```

## Causes

- **Japanese:** the player voice banks (`sgv_vc*.hd`) are in `PCANI/PC??ANI?.XB` on
  that disc, not under `SND/`. The script only globbed `SND/**/*.hd`. It now searches
  every `.hd` in the xbdump. When a bank exists in several archives, the `SND/` copy
  wins (so the jingle keeps its `SND/JGL/JIG_00.XB` name over a `PCDATA/` copy).
- **European start state:** the key-on is a menu voice from `SND/VOICE/MENU/MVC_FC0.XB0`.
  Its samples are still whole in SPU RAM, but its header is no longer in EE RAM, so the
  header scan cannot find it. New fallback: a key-on whose sample address no named bank
  covers is named by the disc bank whose whole `.bd` sits in SPU RAM over that address.
- **Xbdumps must cover every archive.** Build them with
  `cargo run -p hst-data --bin xbdump fixtures/discs/<ID>.iso context/b1111/xb-<ID>`
  (SCES-54535, SCPS-15113). `fixtures/discs/<ID>/` is the raw disc tree, not an xbdump.

## Result

- Regenerated `fixtures/m169/spu_eu_start.csv` (now 2 banks),
  `fixtures/m163a1a/spu_jp_match.csv` (8 banks, +2 PCANI voice banks), and
  `spu_jp_intro.csv` (also +2 PCANI voice banks).
- `spu_eu_late.csv` regenerates identically.
- Commands:
  - `python3 research/tools/fixture_spu.py fixtures/m169/eu-bot-start.p2s OUT --shift 14d00 --xb context/b1111/xb-SCES-54535`
  - `python3 research/tools/fixture_spu.py fixtures/m163a1a/jp-bot-match.p2s OUT --shift 2140 --xb context/b1111/xb-SCPS-15113`
- The test now passes:
  - Europe: 4 key-ons, 46 pitch registers, 16 voices (14 with the driver's loop start,
    3 keyed off and not replayed), 23 volumes.
  - Japan: 6 key-ons, 39 pitch registers, 22 voices (22 driver loop start, 10 keyed off),
    34 volumes.
- The least counts in the test were raised to these: Europe `[4, 46, 16, 23]`,
  Japan `[6, 39, 22, 34]`. US is unchanged (63, 105, 12, 13).

## Not verified / not 1:1

- US save-state CSVs (`spu_s03..05`) were not regenerated with the new script: the
  slot 3–5 state files were not found as files on this machine. The change only adds
  banks (the fallback runs only for an uncovered key-on), so it cannot drop a US bank.
  The test passes on the existing US fixtures.
- The fallback names a bank by its samples still being in SPU RAM. A bank loaded
  earlier whose samples were never overwritten would also match. The test still checks
  the tone's ADSR, sample address, note, root and fine tune against that bank.
- Driver-written loop starts and released voices on EU/JP remain skips, as in T159.

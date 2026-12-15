# B1107: Japanese motion lengths in motion.rs

Task: record the Japanese game's motion lengths so the motion test checks the Japanese release instead of skipping it.

## Before

`tools/check.sh -p hst-sim --test motion motion_lengths_match_the_program -- --nocapture` printed:

    skipped on SCPS-15113 Japan 1.00: no motion recording of its game

US (92 lengths) and Europe (67) were checked. Log: `context/b1107/run1/before.log`.

## What I did

- Checked the Japanese bot-match RAM image (`fixtures/m163a1a/jp-bot-match_ee.bin`, match globals at 0x424880) first. The motion object pointer at player+0x54, its motion number at +0x20, the clip pointer at +0x24 and the clip length at clip+0x2c sit where the US build has them. Whole-frame lengths 30 and 64 are there; characters 0 and 2 are at the US player offset 0x12bc. It is a singles match, so seats 3 and 4 have null player pointers.
- `tools/record_anim.py`: a seat with no player is skipped and the sample is padded with zeros, so the sample layout stays 4 + 0x100 + 4*0x484 bytes (same as `anim_s05.bin`). The docstring now lists the Japanese release. (`tools/rec.py` already had the Japanese disc entry from T159.)
- Recorded: the Japanese disc booted in PCSX2 copy 2 with `HST_PCSX2_BIN=/usr/bin/pcsx2-qt` (the v2.9.52 copy refuses the m163a1a states) and `HST_ISO=fixtures/discs/SCPS-15113.iso`. State `fixtures/m163a1a/jp-bot-match.p2s` in slot 8; emulog confirmed "Loaded state from slot 8". Then `python3 record_anim.py 8 9000 ...` gave `fixtures/m163a1a/jp-bot-anim.bin` (git-ignored): 9000 samples, 102 frames missed (torn reads and skips are logged; the test needs a motion held over three consecutive samples, so it tolerates them).
- Test, `crates/hst-sim/tests/motion.rs`: new const `JAPAN_GLOBALS = 0x424880`. The Japan arm now uses `("m163a1a/jp-bot-anim.bin", "m163a1a/jp-bot-match_ee.bin", JAPAN_GLOBALS, Build::Japan, least 50, least at US rate 50)` instead of skipping. Doc comment updated.

## After

`SCPS-15113 Japan 1.00: 57 (character, motion) lengths checked, 57 at the US rate`, all equal bit for bit. The whole motion test file passes (17 tests). Log: `context/b1107/run1/after.log`.

Reproduced: yes (the skip line before, the 57 checks after).

## Does the test bite

Temporarily I ran the Japanese recording under `Build::Europe`. It failed with 31 mismatches (e.g. character 0, motion 0, mo_pc00_ad00: game 52, port 43.33337), so the comparison is real. Reverted.

## Not verified / not 1:1

- Only two characters (0 and 2) on one court, in a singles match: 57 (character, motion) pairs. Other characters' Japanese clips are not covered by a recording. The length rule is the same per clip file, so no gap is expected.
- Motions from 48 up (team reactions) are excluded, as for the other releases.
- Otherwise none.

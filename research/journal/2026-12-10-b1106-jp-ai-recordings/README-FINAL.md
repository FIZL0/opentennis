# B1106 Japanese AI recordings

Task: the AI tests in ai.rs (timing errors, guesses, aims, singles aims), the ai_serve.rs singles tests and ai_rally.rs were skipped on the Japanese disc (SCPS-15113) because they had no recording. This entry records them with a Japanese player layout.

## Reproduction (before/after)

Before: `tools/check.sh -p hst-sim --test ai -- --nocapture timing_errors guesses_match aims_match` passed, but logged "skipped on SCPS-15113 Japan 1.00: no recording on the Japanese disc" for timing errors, guesses, aims and singles aims. The log is in context/b1106/run1/before.log. The ai_serve singles tests skipped the same way.

After:

- Timing errors check 621 Japanese timing draws (19 change of pace, 8 fast-ball, 69 dive draws).
- Guesses: 251 opponent hits, 29 serves, 1 guess.
- Singles aims check receive [14,0,3,6,2] and rally [36,37,7,6,3]. The receive aim chooser was never in the US recording.
- Singles serves [69,69,4,5,5,1,0]; second serves/net dash [60,55,11,12,11,1,5].
- All 16 tests in ai + ai_serve pass on every disc.

## Finding: singles vs doubles AI layout, not US vs Japan

The earlier claim (M163a1a1a) that the Japanese AI object is 0x10 bytes shorter was wrong. The US singles AI object is laid out the same as the Japanese singles one. The doubles AI object holds the team's own shot record and everything after it (+0xe0 on) 0x10 higher. The Japanese recording is singles, so ai.rs maps the doubles-layout readers with `jp()` (minus 0x10 from +0xf0 on).

## Japanese layout used

- Globals +0x1900 (GM_PTR 0x424880), frame clock 0x1d7b80, AI MT 0x428a30.
- AIParam table 0x319600 with 0x110-byte records (US 0x3174c0 / 0x118). The test tables go through hst_data::columns::us_layout.
- Player record: unchanged through +0x12cc, then:
  - +0x1374.. shifts by 0x34
  - +0x13f0 → 0x13bc
  - +0x3050 / +0x38f8 / +0x3a90 / +0x3d60..+0x3ec4 shift by 0x290 (position 0x3d70 → 0x3ae0)
  - +0x3f95 → 0x3cf5 (shift 0x2a0)
- Character TParam floats start at 0xa0 (US 0xd0): reach heights at +0xac/b0/b4, serve heights at +0xc0.
- Rally block 0x316600 → 0x318740. Path cache 0x424e90 → 0x426790. Seen flags 0x427050 → 0x428950. Path stamps 0x427108/0x427110 → 0x428a08/0x428a10. Stamina floor 0x3fc8d8 → 0x3fea78.

## How the routines were found

A masked instruction match of the US routine against the Japanese RAM (fixtures/ram/jp-match.bin), with immediates and jump targets masked. 48 of 48 words matched and each hit was unique. Field offsets came from walking matched US/Japanese routine pairs and their callees (173 functions) and comparing load/store offsets.

| Routine | US | Japan |
|---|---|---|
| singles aim chooser, receive | 0x3cc700 | 0x3cde10 |
| singles aim chooser, rally | 0x3cce80 | 0x3ce590 |
| doubles aim chooser | 0x3d3080 | 0x3d4650 |
| generator draw | 0x19f5c0 | 0x19e730 |
| kind lock | 0x364100 | 0x364820 |
| singles serve state | 0x3c8f10 | 0x3ca720 |
| doubles serve state | 0x3cee70 | 0x3d0550 |
| contact pick | 0x360010 | 0x360760 |
| singles receive | 0x3c9a40 | 0x3cb250 |
| singles NET | 0x3ca4e0 | 0x3cbcf0 |
| singles BASE | 0x3cb130 | 0x3cc940 |
| singles update | 0x3c8c60 | 0x3ca470 |
| singles message | 0x3c8850 | 0x3ca090 |
| human shot record | 0x3646a0 | 0x364dc0 |
| doubles receive | 0x3cf7b0 | 0x3d0e90 |

## Recordings

All are from fixtures/m163a1a/jp-bot-intro.p2s (Eleanor vs Jun, both CPUs, singles) in our PCSX2 copy, slot 8. They are git-ignored.

- tools/record_jp_aim.py → fixtures/b1106/jp-aim-singles.bin (228 records: 25 receive, 89 rally, 114 exits).
- tools/record_jp_serve.py → fixtures/b1106/jp-serve-singles.bin (7029 frames, 3664 draws) and jp-serve-singles-dash.bin (HST_AI=0:49:3 HST_SERVE_ERROR=25, 9040 frames, 4082 draws).
- Timing errors and guesses reuse fixtures/m163a1a1/jp-bot-ai.bin.
- Both recorders write the US record format with the Japanese regions mapped into it, so the tests only change the table base/record size. They read the stub buffer in 0x8000-byte chunks, because one PINE read_block of ~730 KB fails ("PINE batch failed").

## Not verified / not 1:1

- ai_rally.rs is not recorded for Japan; it moved to B1123. Its recorder copies about 20 regions. Some can't be mapped yet:
  - the +0x1370 block shifts by 4 at its start and by 0x34 from +0x1374
  - the character TParam moved
  - the path object's head doesn't line up between the two RAM dumps

  Guessing these would make a test that proves nothing.
- Doubles aims (`aims_match_the_game`) still skip on Japan. There is no Japanese doubles bot save state. Moved to B1122.
- The ai_serve doubles tests on the Japanese disc replay the US doubles recordings with the US table base, as before. They pass even when the row lookup is wrong, so they are weak on rows. The B1122 recordings would fix that.
- The aim recorder writes formation 0; the Japanese formation wasn't recorded (singles only).
- Both players in the state are right-handed, so the left-hand path isn't covered on Japan.
- The first 7000-frame serve run left no file and printed nothing (stalled or cut off; cause unknown). A rerun with `python3 -u` worked.

## Follow-ups

- B1122: Japanese doubles state + doubles aims/serves.
- B1123: Japanese singles ai_rally recordings.

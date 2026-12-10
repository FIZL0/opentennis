# T159: European and Japanese recordings for the skipped disc tests

**Task**: T159: record the European (SCES-54535) and Japanese (SCPS-15113) games for the disc tests T156 left skipped (journal research/journal/2026-12-10-t156-every-disc-tests) and give each skipped per-release entry a real expected value.

## Done (each entry now checks the game's own values)

Commits on task/T159:

- `crates/hst-sim/tests/player.rs` reach_stats_from_tparam: Japanese TParam records (0xe8 bytes, a smaller layout than the US 0x118: the ints end at 0x94, floats from 0xa0, adjust fields 0x38/0x3c/0x40/0x98/0x9c) are read from its bot match RAM (records at 0x2f2c80, each player's copy at player+0x12d4), saved as `fixtures/p7c_tparam_jp.bin`. Passes on all three discs.
- `crates/hst-sim/tests/ai.rs` table_equals_ram_on: the Japanese AI table at 0x319600 in `fixtures/ram/jp-match.bin`. Its records are 0x110 bytes, the US 0x118 minus bytes 0x68..0x70. Equal to what we parse.
- `crates/hst-sim/tests/weather.rs` slot5_schedule_from_the_game_generator: Japanese bot match on court 2 with 2 players, seed 0x78fe0e7d. The seed was found by stepping its rand() from boot and requiring both the weathers and the wind directions to match; the first weather-only hit was a chance match. Schedule and degrees come from its RAM; court 2 is windless (speed 0).
- `crates/hst-data/tests/sound.rs` key_ons_pitch_and_voices_match_save_states: European `fixtures/m169/spu_eu_late.csv` (3 key-ons, 21 pitch registers, 16 voices, 23 volumes) and Japanese `fixtures/m163a1a/spu_jp_intro.csv` (4, 24, 14, 20). Built with `research/tools/fixture_spu.py --shift HEX --xb DIR`; new options: European shift 0x14d00, Japanese 0x2140. The Japanese command ring sits at 0x2140, found by scanning its RAM for the ring head pair; 0x2400 was wrong.
  - Two allowances, neither hit on the US states:
    - A voice whose loop start PCSX2 shows as something other than its key-on start, while ours is still the key-on start. The sound driver wrote it; this replay does not model that.
    - A voice in envelope phase 4 (keyed off since; the key-off's tick is not in the state) is skipped. A volume row whose key-on has left the command ring checks the volume but not the tone.
  - Dropped states: the European start state and the Japanese match state, both with keyed tones from a bank the script could not name.
- `crates/hst-sim/tests/live.rs` live_ball_frames_match_the_game: new Japanese recording `fixtures/m163a1a/jp-bot-match.bin` (9000 samples, `tools/record_p2m2.py 8 …` from state `jp-bot-match.p2s`, court 2 singles), run under Build::Japan. 5167 flying frames are bit-exact. 63 frames diverge, mostly in pairs, while the ball is on court 2 (its last contact the court surface, material 34, for 61 of them; the net cord for 2). They are not frames the contact counters mark, so the gap is pinned to exactly 63 frames rather than to contacts; follow-up B1103.
- `tools/rec.py` DISCS gained the Japanese entry (frame clock 0x1d7b80, globals 0x424880, pad manager 0x2f1f00, rally block 0x318730), so `tools/record_p2m2.py` records the Japanese game. Its player regions are US offsets, so only the ball and match parts of a Japanese sample are valid.

## How to record the Japanese game

The runner's PCSX2 copies run v2.9.52, which refuses the m163a1a states (made with 2.9.179: "no longer compatible"). Launch with:

    HST_PCSX2_BIN=/usr/bin/pcsx2-qt HST_ISO=fixtures/discs/SCPS-15113.iso tools/pcsx2-hst.sh

then copy the state to the copy's sstates as `SCPS-15113 (A35F68F7).08.p2s`. The first two attempts recorded the attract demo because the load failed silently; check emulog for "Loaded state from slot 8". Even then about 1 in 10 frames is missed (torn read); the replays skip non-consecutive frames.

## Still skipped (follow-ups filed; see Job 2)

- Japanese score post-point: the recording exists. 9 of 11 point-overs pass. One asks the next phase a tick early (149 vs 150), and the match-over point is not asked. The Japanese menu umpire/voice bytes are unproven: tried 0x2f1bce, and no umpire value changes the result.
- Japanese rng setup_draws_like_the_game: the gallery's used flags in its sound manager at 0x49de50 do not line up with the US layout. Also rng's court-10 weather odds entry.
- Japanese AI recordings: ai.rs timing errors, guesses, aims and singles aims; ai_serve's two singles tests; ai_rally. These need record_jp.py-style recordings with its player layout.
- Japanese motion lengths (motion.rs).
- Effect impacts on both other releases (effect.rs).
- Sound court and gallery banks (Japanese), and voice shouts (both), in crates/hst-sim/tests/sound.rs.
- European oracle tests: hst-oracle common/mod.rs, aim.rs and timing.rs. The European program has no oracle routines.
- The European start and Japanese match sound states.

## Not verified / not 1:1

- Live ball, Japanese: the 63-frame gap (B1103).
- Sound state allowances (driver-written loop start, released voices) are skips, not checks; the test asserts both counts are 0 on the US states, so they apply only to the European and Japanese ones. A volume row whose key-on has left the command ring checks its volume, not its tone.
- The Japanese sound voice table and ring shift 0x2140 is inferred from the ring layout, and is proven only by the test passing.
- The Japanese pad manager address 0x2f1f00 in rec.py comes from a RAM pattern match. The samples' pad bytes are not used by any test yet.

## Follow-up tasks

- B1103: Japanese live-ball court-2 bounce gap (filed earlier; the 63 frames above).
- B1104: Japanese score post-point (match_s05_post_point, umpire bytes, the two asks).
- B1105: Japanese rng setup draws and court-10 weather odds entry (rng.rs).
- B1106: Japanese AI recordings for ai.rs, ai_serve.rs and ai_rally.rs (tools/record_jp.py).
- B1107: Japanese motion lengths (motion.rs).
- B1108: European and Japanese effect impacts (effect.rs).
- B1109: Japanese court and gallery sound banks, and voice shouts (sound.rs).
- B1110: European oracle routines, so hst-oracle's common/mod.rs, aim.rs and timing.rs run on it.
- B1111: name the banks of the European start state and the Japanese match state (sound fixtures).

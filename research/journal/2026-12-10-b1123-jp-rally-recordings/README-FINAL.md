# B1123 Japanese singles AI rally recordings

Task: ai_rally.rs skipped on the Japanese disc (SCPS-15113) because it had no recording of the Japanese singles AI. This entry adds a Japanese rally recording and the test that replays it.

## Reproduction (before/after)

Before: `HST_FULL_TESTS=1 tools/check.sh -p hst-sim --test ai_rally singles_receive_matches -- --nocapture` logged "skipped on SCPS-15113 Japan 1.00: no AI recording of its game; its AI/shot tuning differs". No ai_rally test ran on the Japanese disc. The log is in context/b1123/run1/before.log.

After:

- New test `jp_singles_rally_matches_the_game` replays fixtures/b1123/jp-rally-singles.bin. It runs only on the Japanese disc, so only under HST_FULL_TESTS=1, which is when the tests see that disc.
- Receive: 1342 calls (per substate 1034/56/127/125).
- NET: 1706 calls (855/302/204/345).
- BASE: 7288 calls (3335/1295/1012/1646).
- Every call is bit-exact.
- All 17 ai_rally tests pass with HST_FULL_TESTS=1. The log is in context/b1123/run2/after.log.

## Recording

`tools/record_jp_rally.py 8 6000 out.bin`, run in our PCSX2 copy 1 booted on the Japanese ISO (HST_ISO=fixtures/discs/SCPS-15113.iso). Slot 8 is fixtures/m163a1a/jp-bot-intro.p2s: Eleanor vs Jun, both CPUs, singles.

- 6044 frames, 3113 generator draws, 111 MB.
- 0 dropped frames, 0 unhooked calls.
- Scripts: context/b1123/run2/go.sh and rec.sh.
- The first go.sh run exited with "pine: PCSX2 is paused and pad Guide didn't resume it" before recording anything, right after boot. Rerunning the recorder alone on the running copy worked.

## Finding: the Japanese offsets

A scratch script (not kept) paired each US routine with its Japanese twin, followed their calls pairwise (728 function pairs), aligned the instructions by opcode with immediates and jump targets masked (difflib), and tallied every load/store immediate from US to Japan.

Routine pairs (US → Japan):

| Routine | US | Japan |
|---|---|---|
| singles receive | 0x3c9a40 | 0x3cb250 |
| singles NET | 0x3ca4e0 | 0x3cbcf0 |
| singles BASE | 0x3cb130 | 0x3cc940 |
| singles update | 0x3c8c60 | 0x3ca470 |
| singles message | 0x3c8850 | 0x3ca090 |
| human shot record | 0x3646a0 | 0x364dc0 |

Offsets:

- Player record: the whole +0x1370..+0x1390 block is 0x34 lower. +0x1370 → 0x133c, speed +0x1374 → 0x1340, stamina +0x1378 → 0x1344, agility +0x1388 → 0x1354. This corrects B1106's note that the block "shifts by 4 at its start". It doesn't: the store at +0x1370 maps to 0x133c too.
- Other player fields:
  - +0x13f0 → 0x13bc.
  - Shift of 0x290: +0x3050 → 0x2dc0, +0x38f0 and +0x38f8 → 0x3660 and 0x3668, +0x3a90.. → 0x3800.., +0x3d60 and +0x3d70 → 0x3ad0 and 0x3ae0, +0x3df4.. → 0x3b64.., +0x3e90 → 0x3c00, +0x3ec4 → 0x3c34.
  - Shift of 0x2a0: +0x3f95 → 0x3cf5 and +0x3fa5 → 0x3d05.
- Character record (*(ai+8)): the floats at +0xd0..+0x110 are all −0x30 (+0xa0..+0xe0 on Japan). The head at +0..+0x10 is in place, and the hand byte at +4 is 1 or 2 on both.
- Ball (gm+0x88): +0xe0, +0x220.. and +0x8c0 are unchanged.
- Path object (gm+0xa4): +0x50, +0x54, +0x58, +0x5d, +0x60 and +0x1fc are unchanged. B1106 said the path object's head "doesn't line up between the two RAM dumps". The code reads it at the same offsets on both, and the replay proves it.
- Globals:
  - +0x1900 is at 0x424940 (players at 0x4248a4).
  - Seen flags at 0x428950.
  - Path stamps at 0x428a08 and 0x428a10.
  - AI path copy at 0x426790.
  - Stamina floor at 0x3fea78.
  - Frame clock at 0x1d7b80.
  - AI MT at 0x428a30.
  - Generator at 0x19e730.

## Finding: the one NET call that first failed

The first NET call that failed replayed a path the game didn't take. With the US rules the port smashed at path entry 59 (z 7.52, height 2.63). The game took entry 127 (z 13.55, height 2.37, nearest the 2.3 ideal), a stand spot behind the baseline. The Japanese build's smash search allows that spot. The port already has it as hst_sim::build::Build::smash_baseline.

The test now sets Body.build = Build::Japan for recordings with "jp-" in the name. After that every call matches.

## Test changes (crates/hst-sim/tests/ai_rally.rs)

- `layout(name)` gives the table base and record size for each recording: jp- uses 0x319600 and 0x110, anything else uses the US 0x3174c0 and 0x118. replay() uses it.
- `jp_table()` loads the Japanese disc's AIParam.csv through hst_data::columns::us_layout.
- The US-recording tests still skip on the Japanese disc. The skip message now points at the new test.

## Not verified / not 1:1

- The shot records in the path object (+0x70 on, 0x30 per player) read as constant junk through the whole Japanese recording. Their stamps don't follow the frame as they do on the US. The singles receive, NET and BASE calls replay bit-exact with them anyway, so those routines don't depend on them in singles. Where the Japanese game keeps its shot records wasn't found. Doubles would need it (B1122).
- The player's formation byte (US +0x13f4, assumed at 0x13c0) reads junk on Japan. No singles routine read it in the pairing, and the test passes.
- Only tags 1-3 are recorded (receive, NET, BASE). The update and message routines (5, 6), the human shot record (4), and the US tool's knobs (HST_DRIVE, HST_LINE, HST_WINDOW, and the rest) are not in the Japanese recorder. Only a bot-only recording was asked for. HST_AI is kept.
- One recording, with both players right-handed. The left-hand paths aren't covered on Japan.
- The fixture is 111 MB. It is git-ignored, like the US ones.

## Follow-ups

- None new. Doubles stay with B1122.

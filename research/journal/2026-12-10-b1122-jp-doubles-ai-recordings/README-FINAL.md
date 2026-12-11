# B1122 Japanese doubles AI recordings

Task: `aims_match_the_game` (ai.rs) skipped on the Japanese disc (SCPS-15113), and the ai_serve.rs doubles tests replayed the US doubles recordings with the US table base there, because there was no Japanese doubles bot-only save state.

## Reproduction (before/after)

Before (main's code): `HST_FULL_TESTS=1 tools/check.sh -p hst-sim --test ai --test ai_serve -- --nocapture aims_match_the_game doubles` passed, but logged "skipped on SCPS-15113 Japan 1.00: no recording on the Japanese disc" for the aims test. The Japanese doubles serve lines were the US recordings' counts (tosses, swings, aims [9,9,9]; second tosses [11,11,10,1]). Log: context/b1122/run1/before.log.

After: same command, 4 tests pass.

- Japanese doubles aims: 79 chooser calls, by contact kind [27, 11, 21, 13, 7]. Every stick, plan byte and draw count is bit-exact.
- Japanese doubles serves: tosses, swings and aims [9,9,9] come from the Japanese recording (9 serve contacts). These match the US counts by coincidence: the play is the same length. Second serves [11,11,10,2].

Log: context/b1122/run1/after.log.

## The Japanese doubles save state

- fixtures/b1122/jp-bot-doubles.p2s (git-ignored), taken in copy 2's slot 9 right at "試合開始" (match start).
- Menu path from boot (○ confirms):
  - Start → play data 1 → ○.
  - Main menu: Right to みんなでテニス → ○.
  - Right to ダブルス → ○.
  - For each of the four entries, press Down until COM (the list clamps at COM; 12 presses is safe), then ○.
  - Characters: P1 ○ on エレノア (Eleanor). P2's cursor starts on ジュン (Jun); Right lands on the locked "?" and shows 選択できません, so leave it on Jun. P3 ○ on ユウキ (Yuki). P4 ○ on エレノア again (costume 2).
  - 試合開始 → ○.
- Only three characters are unlocked on that play data, so Eleanor appears twice.
- Court さくらが丘公園コート (hard), umpire Suzuki, 1 set of 4 games.
- Player layout in RAM, as checked: P0 Eleanor (menu 1P, row 84), P1 Yuki (3P, row 85), P2 Jun (2P, row 86), P3 Eleanor costume 2 (4P, row 84). The game interleaves the teams: P0 and P2 are team A, P1 and P3 team B.
- AI pointers as on the US game: opponents at AI +0xe4/+0xe8, partner at +0xec.

## Japanese doubles addresses

- Doubles aim chooser 0x3d4650, doubles serve state 0x3d0550 (both from B1106's masked match).
- An instruction-by-instruction compare of the US and Japanese doubles routines shows all 1536 / 1024 opcode halves matching. The differences are in the offsets:
  - The formation byte is read at player +0x13c0 (US +0x13f4) everywhere.
  - Position is at +0x3ae0 (US +0x3d70).
  - In the serve state, the player reads (+0x3c34 going, +0x3cf5) and the globals move exactly as in the singles serve state.
  - The table reads move by the Japanese record's 8 missing bytes.

## Tools

- `tools/record_jp_aim.py <slot> <frames> <out> doubles`: hooks the doubles chooser and records own, partner and opponents' spots plus the formation byte, in the US record format.
- `tools/record_jp_serve.py` now also hooks the doubles serve state (tag 3).
- Both now wait for the state load to land (1 s, then 5 frames) and stop with an error if the frame clock goes back. The first serve runs lost to that race: the load landed after the patches, which were then overwritten. The run waited about 43k frames to the match's end and wrote header-only files.
- Recordings (git-ignored):
  - fixtures/b1122/jp-aim-doubles.bin: `record_jp_aim.py 9 15000 … doubles`, 158 records.
  - fixtures/b1122/jp-serve-doubles.bin: `record_jp_serve.py 9 9000`.
  - fixtures/b1122/jp-serve-doubles-second.bin: `HST_SERVE_ERROR=25 record_jp_serve.py 9 9000`. A screenshot at its end shows the match still on.

## Not verified / not 1:1

- The formation byte was 0 in every Japanese doubles aim call (as in the US slot-5 recording), so the defensive-formation branch of the doubles aim isn't covered on Japan.
- Row 86 (Jun) never served in the 9000-frame serve runs. Serves cover rows 84 and 85 only. Aims cover rows 84, 85 and 86.
- All four players are right-handed, so the left-handed serve aim isn't covered on Japan.
- The 15000-frame aim run may have run past the match's end (the match was over when checked later). Calls stop there, so it only means fewer records, not wrong ones.
- No mutation check yet that a wrong row lookup fails the doubles serve tests.

Reproduced: yes.

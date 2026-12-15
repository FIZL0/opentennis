# B1104: Japanese score post-point (match_s05_post_point on the Japanese bot match)

**Task**: B1104: make match_s05_post_point run on the Japanese bot match (`fixtures/m163a1a/jp-bot-match.bin` + `jp-bot-match_ee.bin`), find its menu umpire/voice bytes, fix the one-tick-early ask (149 vs 150) and the match-over ask that T159 reported (journal research/journal/2026-12-10-t159-other-release-disc-tests).

## Done

- Reproduced (before: main's code with the Japanese branch enabled, menu bytes read at the Japanese offset):

      SCPS-15113 Japan 1.00: m163a1a/jp-bot-match: 11 point-over phases (call line ends [(5, 0), (2, 34), (5, 35)]), 2 change-ends phases
      SCPS-15113 Japan 1.00: m163a1a/jp-bot-match: 2 off:
      vsync 39423: Some(Point): port asked early (Some((Serve, 149))), game at tick 150
      vsync 40370: call 5: Some(Point): asked None, game MatchOver at 189

  With the US menu offset the test panicked first ("no table at the US program's 0x4143a0"): the US menu offset reads garbage umpire/voice bytes in Japanese RAM.

- Cause: neither is a flow bug. Both are samples the recorder dropped.
  - vsync 39423: the point-over's last recorded sample is tick 138 (v39562), the next is the serve phase at tick 5 (v39580). The sample holding the ask (tick 149) is missing, so the test kept stepping into the serve phase and reported the port's ask at 149 against the serve phase's tick 150.
  - vsync 40370: same thing. The sample at tick 190 holding the ask is missing (v40560 tick 189, then v40590 serve tick 27). The next sample with an ask byte was the serve phase asking for the rally (value 3) at tick 189, which the test read as "match over". It was never a match-over point.
  - Proof: `fixtures/m163a1a/jp-bot-match-2.bin` is a second recording of the same match from the same state (made by T159, unused). It has both samples: the ask at tick 149 (v39573) and at tick 190 (v40561), exactly what the port asks. But `-2` drops a change-ends ask itself (vsync 37218), so neither recording alone is complete.

- Fix, in `crates/hst-sim/tests/score.rs` only. `crates/hst-sim/src/flow.rs` is unchanged; it was right.
  - `post_point_replay` takes a list of recordings of one match. `merged` keeps the first recording's samples and fills each gap from the others, keyed on the game's own frame counter (match object +0x50), not the recorded vsync. The vsync is read apart from the match state, and at 951 vsyncs the two recordings were a tick apart. The recordings must agree on the match (+0x50..0x60 and the score) at every counter value each of them holds once (a value can repeat inside one recording while it loads, so those are not compared): 0 disagreements.
  - Japanese menu umpire/voice bytes: 0x2ef7de + 0x23f0 = 0x2f1bce (umpire, then voice). The bytes before them line up with the US menu block (ff ff ff ff 01 00 ...). Values: umpire 0, voice a.
  - The voice clips prove it. The Japanese disc's umpire banks' call clips, measured with hst-base's `centre_frames` in a scratch test (not committed), in frames, for out, fault, double fault, let, out after net (umpire voice: clips):
    - umpire 0 voice a [27, 30, 50, 28, 30]
    - u1a [36, 34, 55, 36, 40]
    - u2a [29, 31, 51, 30, 32]
    - u3a [34, 33, 57, 34, 34]
    - u4a [34, 39, 54, 30, 32]
    - u0b [40, 44, 64, 40, 42]
    - u1b [56, 44, 116, 76, 40]
    - u2b [59, 56, 81, 47, 58]
    - u3b [36, 35, 58, 36, 35]
    - u4b [32, 34, 46, 31, 33]

    The recorded line ends (fault 34, out after net 35 twice) are clip + VOICE_LAG (5), or one less only for umpire 0 voice a. The test now checks the Japanese line ends against umpire 0's clips, as it does the US and European ones, and asserts the RAM bytes are 0, 0.
  - The scoreboard flow alone does not tell umpires apart: every umpire 0..4 with either voice passes the flow check (umpire 5, which has no voice bank and whose countdowns read as zeros, fails it). That is why T159 saw "no umpire value changes the result".
- Result after the fix: `tools/check.sh -p hst-sim --test score` gives TESTS PASSED: 15 tests. The Japanese line reads "11 point-over phases (call line ends [(5, 0), (5, 35), (2, 34), (5, 35)]), 2 change-ends phases". The test asserts more than 10 point-overs and at least 2 change-ends phases.

Reproduced: yes.

## Not verified / not 1:1

- The first point-over of the Japanese recording (vsync 36893, out after net) settles on umpire 0's 36-tick countdown. Her line (clip 30 + 5 = 35) should end first, but under longer countdowns the search finds it ending at 37, two ticks late. Calls settled on their countdown are left out of the clip check (none on the US or European recordings). Why it was late is not known. It may be the recorder's start right after the state load; not checked.
- The umpire clip lengths come from a scratch test against the Japanese disc, using the US program's sound tables (the mixer reads the US main program). Not kept as a test; the numbers are typed into score.rs like the US and European ones.
- The ask timing on the two dropped samples is proven from the second recording, not the first.

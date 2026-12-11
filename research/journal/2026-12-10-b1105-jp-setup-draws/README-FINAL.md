# B1105: Japanese setup draws in rng.rs setup_draws_like_the_game

## Task

The test skipped the Japanese disc (SCPS-15113). The US setup recordings include court 10, whose weather odds differ on the Japanese disc. T159 (`research/journal/2026-12-10-t159-other-release-disc-tests`) found that the gallery's used flags in the Japanese sound manager (0x49de50) do not line up with the US layout (+0x1d0).

## Reproduced

- Before: `cargo test -p hst-sim --test rng setup_draws_like_the_game -- --nocapture` printed "skipped on SCPS-15113 Japan 1.00: its court 10 weather odds differ from the recorded US setups'".
- After: it prints "on SCPS-15113 Japan 1.00", and the test passes on all three discs.
- Flipping one voice-bank flag in the Japanese fixture makes it fail ("player 0 voice bank"), so the Japanese branch really checks.

## Findings

- The Japanese game has no gallery used flags and no gallery pick at all. Its program has no code that clears or sets four flag bytes in the sound manager. It makes one fewer call to the shared generator's draw than the US program (12 vs 13 call sites); the missing one is the US gallery pick. In its RAM the sound manager is 0x10 bytes shorter at that spot, and the byte where US keeps flags holds unrelated data. So there is no layout to find: on Japan the test checks no gallery pick.
- Not observable in RAM either way: the shared generator is reseeded at the first point (intro state: 5 draws past Mt::new(match seed); match state: 14), before any later shared draw. A gallery draw or its absence therefore leaves no trace in generator states.
- Japanese addresses (research only): globals 0x424880 (court +0x10, players +0x24, match seed +0xbc, games +0xc4, sets +0xc8); rand() state u64 at 0x1b6fa8; voice-bank b flag at player +0x1548 (US +0x17d8 minus 0x290, same neighbouring values); AI object player +0x80; AI generator 0x428a30; schedule/wind at match object +0xd8/+0x11c.
- The setup seed is the rand() output 0x78fe0e7d (as in weather.rs). Voice banks [1, 0] match RAM. The AI generator is reached from the last AI reseed (175 draws in the intro state, 5534 in the match state).

## Done

- `research/tools/setup_ram_jp.py` writes the Japanese records in the p3d3 record layout (pick 0xffffffff, used flags 0) from `fixtures/m163a1a/jp-bot-intro.p2s` and `fixtures/m163a1a/jp-bot-match.p2s` into `fixtures/b1105/setup_ram_jp.bin`. Both fixture paths are git-ignored.
- `crates/hst-sim/tests/rng.rs` `setup_draws_like_the_game`: on the Japanese disc it reads that fixture instead of the US ones (no same-character P3f states). It checks voice banks, the seed walk-back and the AI generator, and asserts the records hold no gallery pick. The US_WEATHER release list is gone.

## Not verified / not 1:1

- Only one Japanese setup was recorded: court 2, singles, two different characters, both CPU. It was recorded twice (intro and match states). No doubles, same-character, human-player or court-10 Japanese setup was recorded. The only Japanese states on hand are these two; making more means driving the Japanese menus.
- The absence of a Japanese gallery pick comes from its program's code, not from a RAM capture (the reseed at the first point hides it).
- Our sim still draws the gallery pick in the Japanese build (`play.rs`). It changes no generator state the match uses (the shared generator is reseeded at the first point); it only decides which gallery bank sounds. B1109 covers this.

# B1118 Japanese crisp hit tone

## Task

The Japanese build plays the crisp racket tone (court bank program 6, key 4) at volume 0x20. The US build uses 0x62.
The Japanese build also plays it on serves, where the US rule plays none. Checked against `fixtures/m163a1a/jp-hits.bin`, frames 606, 2938 and 6827.

The test `hit_sounds_match_the_game` mapped 0x62 to 0x20 on the Japanese disc itself (journal 2026-12-10-b1109). It never checked that a crisp tone played where none was due.

## Reproduced

The test was made strict first: the volume mapping was removed, and a new check was added that no crisp tone (at 0x62 or 0x20) keys on for a hit whose predicted plays have none.

On the unchanged sound code it failed on the Japanese disc: "hit 1 at frame 606: a crisp tone keyed, none due". That hit was a clean (grade 1), sweet (offset 0) first serve in a singles match with two players, without a strong toss.

## Port

- `hst_sim::build::Build::crisp()` returns `(volume, every_serve)`: US and Europe give `(0x62, false)`, Japan gives `(0x20, true)`.
- `sound::Hit` has a new field `build`. `hit_sounds` plays the crisp tone at the build's volume. On a serve it plays whenever `every_serve` is true. Otherwise it still plays only with one player or after a strong toss.
- `play.rs` passes `g.build` into the `Hit`.
- The rest of the crisp rule is the same in both builds, as far as the recording shows: the hit is clean, sweet, not a lob, drop or dive, and has no overpowering gap of 4 or more.

## Result

- `HST_FULL_TESTS=1 tools/check.sh -p hst-sim --test sound` passes 18 tests on all three discs (US, Europe, Japan), with the strict check.
- On the Japanese disc, every clean, sweet serve in the recording keyed the crisp tone. No US or European hit keyed one that was not due.
- `tools/check.sh -p hst-sim --test rng` passes. Clippy is clean.

## Not verified / not 1:1

- The Japanese rule comes from one singles recording (7000 samples). A Japanese serve after a strong toss, a Japanese doubles match and a Japanese one-player game were not seen apart.
- No decompile of the Japanese program exists here. "Every serve" is fitted to the recording, not read from code.

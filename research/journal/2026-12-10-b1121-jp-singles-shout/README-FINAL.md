# B1121 Japanese singles crowd: two applause shouts

## Task

The Japanese disc's singles gallery banks (galsg, every court) have applause shout program 5 with keys 0 and 1 only, no key 2.
Our `sound::Gallery` cycled keys 0, 1, 2 for the shout that follows applause, so every third shout asked for a sound the disc does not have.

## Method

Black-box, on the Japanese game in PCSX2.

- Copy 4, state `fixtures/m163a1a/jp-bot-match.p2s` loaded as slot 8. It needed the system `pcsx2-qt` (v2.9.179), launched with `HST_PCSX2_BIN=pcsx2-qt`, because the slot's v2.9.52 refuses that state.
- Script: `scripts/b1121_shouts.py` (in this journal dir). It loads the state, then 7 times hands the gallery manager the applause shout as its pending reaction (due next tick, no chain), and logs the gallery key-ons for 90 frames each.
- The shout's key shows by its tone's sample in the bank: key 0 at sample offset 0, key 1 at offset 20112.
- Scratch output: `context/b1121-run1.txt`.

## Result

Rounds played key 0, 1, 0, 1, 0, 1, 0. The Japanese singles crowd takes turns over two shouts: never silent, never a third.

## Change

- `hst_sim::build::Build::applause_shouts(players)` gives 2 for Japan with 2 players (singles), otherwise 3.
- `sound::Gallery` has a new pub field `build` (serde default `Us`). `react()` reads it for program 5's turn count.
- `play::build_rules::apply` sets `g.gallery.build`.
- New test `applause_shouts_take_turns` in `crates/hst-sim/tests/sound.rs`: US singles and doubles and Japanese doubles give 0, 1, 2, 0, 1; Japanese singles gives 0, 1, 0, 1, 0.
- `tools/check.sh -p hst-sim --test sound`: 18 passed.

## Not verified / not 1:1

- Japanese doubles still cycles three shouts (its galdv banks have key 2), but no Japanese doubles state existed to check it in the game.
- The groan shout (program 6, two keys) was not re-checked on Japan.
- The intro and ceremony galleries keep the default build (they never play the applause shout).
- The poke shows only the turn order, not the original's logic for choosing the count.

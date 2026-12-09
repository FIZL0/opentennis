# F95 — computer doubles teams drawn by play style (Daily challenge and Gauntlet)

## Rule

A computer team is one of: net player + all-rounder, net player + baseliner, two all-rounders, or baseliner + all-rounder. Never two baseliners, and never two net players.

Styles come from the character data on the disc (TParam.csv's type column, the same one the character select shows). The data has a fourth style, Big Server. It pairs as an all-rounder: the brief names only three styles, and a big server is neither of the two that must not double up. Mod characters use their own style: an installed mod's style at startup, and a store character's style from the store listing, so the Modded daily draws the same on every machine. An unknown style counts as all-rounder.

## Stock Daily and Team up's team run

Each tier's second computer player is the first of the day's shuffled characters that is not drawn yet and whose style pairs with the tier's player. The draw is seeded by the date and uses only disc data, so it is the same on every machine. With no styles (all all-rounders) it gives exactly the draw from before.

A day already under way when this lands may see its second players change on the update.

## Modded Daily

The tier's second store character is the first character after its place in the draw that pairs (by the store's style). If no store character pairs, a stock character that pairs is used. A store character that can't be fetched is replaced by a stock character that still pairs with its teammate.

## Gauntlet doubles and team-up runs

The rung's first computer player is drawn only among those that have an allowed partner on the rung. The partner is another character of the rung that pairs. If the rung has none, another character from the nearest rung that has one is used. Only then is the foe's character shown in another costume. Singles draws are unchanged.

## Tests

- `daily_challenge/tests_kinds.rs`: `team_styles_pair_as_asked`; `daily_computer_teams_are_allowed_pairs` over 800 days × Stock/Modded × the disc's styles, plus lopsided and random style tables; `daily_teams_unchanged_without_styles`; `modded_daily_teams_are_allowed_pairs` with catalogs of 1–30 store characters, including one where all are net players and cases with stand-ins.
- `gauntlet/tests_teams.rs`: `gauntlet_computer_teams_are_allowed_pairs` over many seeds, 12 matches each, for doubles and team-up; `singles_and_unstyled_draws_unchanged`.

All pass: `tools/check.sh -p hst main_menu` runs 735 tests.

## Not verified / not 1:1

This is our own front-end addition. Daily challenge and Gauntlet are not in the original game, so there is nothing to match against the original, and no PINE or oracle check applies.

Not checked live in the running game (unit tests only).

Mod characters installed after the game started (from the Mods screen, without a restart) are counted as all-rounders until the next start.

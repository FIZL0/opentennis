# Concept: menu charm

Rough concept, not for main as is.

    git switch concept/menu-charm
    cargo build --release -p hst

## 1. Challenge and Gauntlet pick on the normal roster

- **Challenge:** pressing ✕ on a playable match opens the normal character select. You pick 1P. In a doubles match,
  2P is your computer partner, and you pick it after your own pick, as the original does. The opponents' columns
  are locked to the match. A strip under the columns shows the match's conditions, and "Play match" starts it.
- **Gauntlet:** Setup lost its Character row. Its last row, "Choose your player", opens the same select with a
  Random opponent.
- **Back (○):** returns you to the Challenge list or the Gauntlet setup.

Shots: `HST_MENU=challenge-roster`, `challenge-roster-doubles`, `gauntlet-roster`.

## 2. Main menu options (pictures only; input is unchanged)

- `HST_MAIN_STYLE=a`, *Original spirit*: the original's park diorama. Mode booths sit on a stone ring with a
  mascot on each roof, the chosen booth at the front, and its name large and outlined. Clouds drift, the fountain
  sprays and a tip ticker scrolls.
- `HST_MAIN_STYLE=b`, *Clubhouse*: the golf / Get a Grip style. Big colour tiles with mascots peeking over them, a
  ball hopping along the chosen tile, a player card, a slowly panning court photo and the ticker.
  Round 2: the chosen mascot pops up, rocks and greets you in a bubble ("Let's play!"). The sky follows the hour
  (morning, day, sunset, night; `HST_CLUB_HOUR=18` to pick one). Taglines wrap to two lines. The player card
  shows the saved names in turn, slot 1's character live in 3D, the real Challenge class, cleared count and tier,
  and the Gauntlet best. The original's Data > Stats rows (matches, fastest serve, service game wins, sweet spot
  hits, net play, forehands, misses, double faults) are listed as "not tracked yet". `HST_CLUB_RAW=1` shows the
  disc's court photo untreated.

Shot with `HST_MENU=main HST_MAIN_STYLE=a tools/shot.sh out.png`. With the variable unset, the menu is the current
one.

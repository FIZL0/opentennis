# SPEC — Hot Shots Challenge mode (R15)

Behaviour of the original's Challenge mode, for a clean-room port. Every number below was read from the user's own
disc (the match table `challenge.csv` and the menu's message list) or observed in how the original reacts; none of it
is shipped. The menus around it are ours to design (PLAN.md); the **match setup, the unlock rules and the rank rules
are exact**. Indexes are 0-based unless a column says otherwise. Character numbers: 0 Ashley, 1 Cody, 2 Jun, 3 Kaito,
4 Momoko, 5 JJ, 6 Carol, 7 Big Chief, 8 Miranda, 9 Kent, 10 Lola, 11 Will, 12 Gloria, 13 Suzuki.

## 1. The ladder in one paragraph

Challenge mode is a list of 66 numbered matches in 7 ranks (0–6). The player starts at rank 0. A match can be played
once the player's rank has reached the match's rank and the matches it needs have been won. Winning a match for the
first time may unlock things (a character, costumes, an umpire, a court) and counts towards the rank: win enough of
a rank's matches and the player's rank goes up by one. Rank 6 is reached by clearing rank 5 and holds 28 extra
matches that only unlock costumes and never change the rank. Losing a match counts a loss against it; one loss
lifts the match's rules (the player's own settings apply, changeable as usual), a second loss also swaps in the
weaker computer player, and a third shows a loading hint. Nothing in Challenge mode
ends: matches can be replayed, but only a first win pays.

## 2. The match table

The table is `challenge.csv` (Shift-JIS, a header row, then one row per match, 39 cells). The cells, in order, and what
the original does with each:

| cell | meaning |
|--:|---|
| 0 | the match's number (0..65); the row's position equals it |
| 1 | the match's **rank** (0..6) |
| 2 | **wins needed** to raise the rank: how many of this rank's matches must be cleared. 0 for rank 6's matches (they never raise the rank). Ranks 0..5 need 4, 4, 5, 6, 7, 6 |
| 3, 4 | the two matches that must be **cleared** first (99 = none) |
| 5 | format: 0 singles, 1 doubles |
| 6 | court number (0..10); 99 = drawn from the courts the player owns (section 6) |
| 7 | sets: 1, 3 (the original shows "1 set" / "3 sets"; a 3-set match is first to 2 sets, a 5 would be first to 3) |
| 8 | games a set is played to (2, 4 or 6) |
| 9 | grade restriction (99 = none): 0 beginners only, 1 up to intermediate (2 experts only exists in the menu text but no row uses it); the character pick is limited to that grade |
| 10 | handicap on the human side (99 = none; otherwise "x1" for 0, "x2" for 1). 99 in every shipped row |
| 11, 12 | reward: item category and index (section 7); 99 = none. One reward per row |
| 13 | fixed camera ("Camera - same side") when not 99 |
| 14 | shot markers off when not 99 |
| 15–22, 23–30, 31–38 | up to three **opponent groups** of eight cells each; a group whose first cell is 99 is unused. Doubles rows use two groups, singles rows one |

An opponent group is: **A** the computer-player number (an AI table row: block·14 + character; the character is
the number modulo 14), **B** strategy (0 none, 1 and 2: stored swapped, so a 1 in the table is the *defensive*
formation (2) and a 2 is the *attacking* formation (1), the same formation numbering the doubles placement uses),
**C** costume number (0..9; 99 = any: the opponent keeps the costume it gets, avoiding a clash with the player's),
**D** handicap for that player (99 = none; 99 in every shipped row), **E** the *weak* computer-player number used
when the match has been lost twice (section 5), then three unused cells. A strategy cell of 99 (second opponent of a doubles row) means none, like 0. A weak number equal to the row's own number (or 99) changes nothing on a second loss.

Where a doubles row sets a strategy, it is the formation the two computer players open the first point in.

### 2.1 Every row, decoded

Court names are the menu's two-line names. Rewards name the item (section 7). "needs cleared" lists cells 3 and 4.
Strategy `-` means none.

| id | rank | wins to rank up | format | court | sets × games | needs cleared | rules | opponents (character, costume, strategy; weak) | rewards |
|--:|--:|--:|---|---|---|---|---|---|---|
| 0 | 0 | 4 | singles | 1 Aloha Beach Tennis Court | 1 × 4 | - | - | Ashley (row 0), costume 1, -; weak row 56 | court 1 Aloha Beach Tennis Court |
| 1 | 0 | 4 | singles | random | 1 × 4 | - | - | Jun (row 2), costume 0, -; weak row 58 | Jun (character, costumes 0-3) |
| 2 | 0 | 4 | singles | random | 1 × 4 | 0, 1 | - | Cody (row 1), costume 1, -; weak row 57 | umpire 1 |
| 3 | 0 | 4 | singles | random | 1 × 4 | 0, 1 | - | JJ (row 5), costume 0, -; weak row 61 | JJ (character, costumes 0-3) |
| 4 | 0 | 4 | doubles | 7 Wild Green Tennis Court | 1 × 4 | 2, 3 | - | Jun (row 2), costume 1, -; weak row 58 / JJ (row 5), costume 1, 99; weak row 61 | court 7 Wild Green Tennis Court |
| 5 | 1 | 4 | singles | random | 1 × 4 | - | - | Ashley (row 14), costume 5, -; weak row 70 | Ashley costumes 5-8 |
| 6 | 1 | 4 | singles | random | 1 × 4 | - | - | Cody (row 15), costume 5, -; weak row 71 | Cody costumes 5-8 |
| 7 | 1 | 4 | doubles | 8 Nakagawa River Courts | 1 × 4 | 5, 6 | - | Jun (row 2), costume 2, -; weak row 58 / Ashley (row 0), costume 2, 99; weak row 56 | court 8 Nakagawa River Courts |
| 8 | 1 | 4 | singles | random | 1 × 4 | 7 | - | Jun (row 16), costume 5, -; weak row 72 | Jun costumes 5-8 |
| 9 | 1 | 4 | doubles | random | 1 × 4 | 7 | - | JJ (row 19), costume 5, -; weak row 75 / Ashley (row 14), costume 6, 99; weak row 70 | JJ costumes 5-8 |
| 10 | 2 | 5 | doubles | 10 Miyabi Tennis Grove | 1 × 4 | - | - | Cody (row 15), costume 6, -; weak row 71 / Jun (row 16), costume 6, 99 | court 10 Miyabi Tennis Grove |
| 11 | 2 | 5 | singles | random | 1 × 4 | - | shot markers off | Suzuki (row 13), costume 0, -; weak row 69 | Suzuki (character, costumes 0-3) |
| 12 | 2 | 5 | singles | random | 1 × 4 | 10, 11 | - | Momoko (row 4), costume 0, -; weak row 60 | Momoko (character, costumes 0-3) |
| 13 | 2 | 5 | singles | random | 1 × 4 | 12 | - | Kaito (row 3), costume 0, -; weak row 59 | Kaito (character, costumes 0-3) |
| 14 | 2 | 5 | doubles | random | 1 × 4 | 12 | - | Kaito (row 3), costume 1, -; weak row 59 / Momoko (row 4), costume 1, 99; weak row 60 | umpire 2 |
| 15 | 2 | 5 | singles | 9 Temple of Olympia Court | 1 × 4 | 13, 14 | camera fixed | Momoko (row 4), costume 1, -; weak row 60 | court 9 Temple of Olympia Court |
| 16 | 3 | 6 | singles | random | 1 × 4 | - | beginners only | Carol (row 6), costume 0, -; weak row 62 | Carol (character, costumes 0-3) |
| 17 | 3 | 6 | singles | random | 1 × 4 | - | - | Suzuki (row 27), costume 5, -; weak row 83 | Suzuki costumes 5-8 |
| 18 | 3 | 6 | singles | random | 1 × 4 | 16, 17 | - | Big Chief (row 7), costume 0, -; weak row 63 | Big Chief (character, costumes 0-3) |
| 19 | 3 | 6 | singles | random | 1 × 4 | 16, 17 | camera fixed | Momoko (row 18), costume 5, -; weak row 74 | Momoko costumes 5-8 |
| 20 | 3 | 6 | singles | random | 1 × 4 | 18, 19 | - | Gloria (row 12), costume 0, -; weak row 68 | Gloria (character, costumes 0-3) |
| 21 | 3 | 6 | doubles | random | 1 × 4 | 18, 19 | - | Kaito (row 17), costume 5, -; weak row 73 / JJ (row 19), costume 6, 99; weak row 75 | Kaito costumes 5-8 |
| 22 | 3 | 6 | doubles | random | 3 × 2 | 20, 21 | shot markers off | Suzuki (row 27), costume 6, -; weak row 83 / Big Chief (row 7), costume 3, 99; weak row 63 | umpire 3 |
| 23 | 3 | 6 | singles | 2 Western Prairie Tennis Court | 3 × 2 | 20, 21 | shot markers off | Big Chief (row 7), costume 1, -; weak row 63 | court 2 Western Prairie Tennis Court |
| 24 | 4 | 7 | singles | random | 1 × 6 | - | beginners only | Miranda (row 8), costume 0, -; weak row 64 | Miranda (character, costumes 0-3) |
| 25 | 4 | 7 | singles | random | 3 × 2 | - | shot markers off | Carol (row 20), costume 5, -; weak row 76 | Carol costumes 5-8 |
| 26 | 4 | 7 | singles | random | 3 × 2 | 24, 25 | camera fixed | Big Chief (row 21), costume 5, -; weak row 77 | Big Chief costumes 5-8 |
| 27 | 4 | 7 | singles | random | 1 × 6 | 24, 25 | shot markers off | Gloria (row 26), costume 5, -; weak row 82 | Gloria costumes 5-8 |
| 28 | 4 | 7 | singles | random | 1 × 6 | 26, 27 | beginners only | Kent (row 9), costume 0, -; weak row 65 | Kent (character, costumes 0-3) |
| 29 | 4 | 7 | singles | random | 1 × 6 | 26, 27 | shot markers off | Lola (row 10), costume 0, -; weak row 66 | Lola (character, costumes 0-3) |
| 30 | 4 | 7 | singles | random | 1 × 6 | 28, 29 | beginners only | Will (row 11), costume 0, -; weak row 67 | Will (character, costumes 0-3) |
| 31 | 4 | 7 | doubles | 6 Grand Palais Indoor Court | 3 × 2 | 30 | camera fixed | Kent (row 9), costume 1, -; weak row 65 / Will (row 11), costume 2, 99; weak row 67 | court 6 Grand Palais Indoor Court |
| 32 | 5 | 6 | singles | random | 1 × 6 | - | camera fixed | Miranda (row 22), costume 5, -; weak row 78 | Miranda costumes 5-8 |
| 33 | 5 | 6 | singles | random | 1 × 6 | - | shot markers off | Kent (row 23), costume 5, -; weak row 79 | Kent costumes 5-8 |
| 34 | 5 | 6 | doubles | 4 Queen's Tennis Garden | 3 × 2 | 32, 33 | shot markers off | Carol (row 20), costume 6, -; weak row 76 / Gloria (row 26), costume 6, 99; weak row 82 | court 4 Queen's Tennis Garden |
| 35 | 5 | 6 | singles | random | 1 × 6 | 32, 33 | up to intermediate | Lola (row 24), costume 5, -; weak row 80 | Lola costumes 5-8 |
| 36 | 5 | 6 | singles | random | 1 × 6 | 34, 35 | up to intermediate | Will (row 25), costume 5, -; weak row 81 | Will costumes 5-8 |
| 37 | 5 | 6 | doubles | random | 3 × 2 | 34, 35 | camera fixed | Big Chief (row 21), costume 6, -; weak row 77 / Kent (row 23), costume 6, 99; weak row 79 | umpire 4 |
| 38 | 6 | - | singles | random | 1 × 6 | - | shot markers off | Ashley (row 42), costume 4, - | Ashley costume 4 |
| 39 | 6 | - | doubles | random | 1 × 6 | 38 | shot markers off | Ashley (row 42), costume 9, - / Cody (row 43), costume 9, - | Ashley costume 9 |
| 40 | 6 | - | singles | random | 1 × 6 | 38 | shot markers off | Cody (row 43), costume 4, - | Cody costume 4 |
| 41 | 6 | - | doubles | random | 1 × 6 | 40 | shot markers off | Cody (row 43), costume 9, - / Jun (row 44), costume 9, - | Cody costume 9 |
| 42 | 6 | - | singles | random | 1 × 6 | 40 | shot markers off | Jun (row 44), costume 4, - | Jun costume 4 |
| 43 | 6 | - | doubles | random | 1 × 6 | 42 | shot markers off | Jun (row 44), costume 9, attacking / Ashley (row 42), costume 9, - | Jun costume 9 |
| 44 | 6 | - | singles | random | 1 × 6 | 42 | shot markers off | JJ (row 47), costume 4, - | JJ costume 4 |
| 45 | 6 | - | doubles | random | 1 × 6 | 44 | shot markers off | JJ (row 47), costume 9, - / Kaito (row 45), costume 9, - | JJ costume 9 |
| 46 | 6 | - | singles | random | 1 × 6 | 44 | shot markers off | Suzuki (row 55), costume 4, - | Suzuki costume 4 |
| 47 | 6 | - | doubles | random | 1 × 6 | 46 | shot markers off | Suzuki (row 55), costume 9, defensive / JJ (row 47), costume 9, - | Suzuki costume 9 |
| 48 | 6 | - | singles | random | 1 × 6 | 46 | shot markers off | Momoko (row 46), costume 4, - | Momoko costume 4 |
| 49 | 6 | - | doubles | random | 1 × 6 | 48 | shot markers off | Momoko (row 46), costume 9, - / Carol (row 48), costume 9, - | Momoko costume 9 |
| 50 | 6 | - | singles | random | 1 × 6 | 48 | shot markers off | Kaito (row 45), costume 4, - | Kaito costume 4 |
| 51 | 6 | - | doubles | random | 1 × 6 | 50 | shot markers off | Kaito (row 45), costume 9, attacking / Gloria (row 54), costume 9, - | Kaito costume 9 |
| 52 | 6 | - | singles | random | 1 × 6 | 50 | shot markers off | Carol (row 48), costume 4, - | Carol costume 4 |
| 53 | 6 | - | doubles | random | 1 × 6 | 52 | shot markers off | Carol (row 48), costume 9, - / Big Chief (row 49), costume 9, - | Carol costume 9 |
| 54 | 6 | - | singles | random | 1 × 6 | 52 | shot markers off | Big Chief (row 49), costume 4, - | Big Chief costume 4 |
| 55 | 6 | - | doubles | random | 1 × 6 | 54 | shot markers off | Big Chief (row 49), costume 9, - / Suzuki (row 55), costume 9, - | Big Chief costume 9 |
| 56 | 6 | - | singles | random | 1 × 6 | 54 | shot markers off | Gloria (row 54), costume 4, - | Gloria costume 4 |
| 57 | 6 | - | doubles | random | 1 × 6 | 56 | shot markers off | Gloria (row 54), costume 9, - / Momoko (row 46), costume 9, - | Gloria costume 9 |
| 58 | 6 | - | singles | random | 1 × 6 | 56 | shot markers off | Miranda (row 50), costume 4, - | Miranda costume 4 |
| 59 | 6 | - | doubles | random | 1 × 6 | 58 | shot markers off | Miranda (row 50), costume 9, attacking / Will (row 53), costume 9, - | Miranda costume 9 |
| 60 | 6 | - | singles | random | 1 × 6 | 58 | shot markers off | Kent (row 51), costume 4, - | Kent costume 4 |
| 61 | 6 | - | doubles | random | 1 × 6 | 60 | shot markers off | Kent (row 51), costume 9, defensive / Miranda (row 50), costume 9, - | Kent costume 9 |
| 62 | 6 | - | singles | random | 1 × 6 | 60 | shot markers off | Lola (row 52), costume 4, - | Lola costume 4 |
| 63 | 6 | - | doubles | random | 1 × 6 | 62 | shot markers off | Lola (row 52), costume 9, - / Kent (row 51), costume 9, - | Lola costume 9 |
| 64 | 6 | - | singles | random | 1 × 6 | 62 | shot markers off | Will (row 53), costume 4, - | Will costume 4 |
| 65 | 6 | - | doubles | random | 1 × 6 | 64 | shot markers off | Will (row 53), costume 9, attacking / Lola (row 52), costume 9, - | Will costume 9 |

## 3. Progress state

Per match there is one state: **locked**, **new** (playable, never viewed), **seen** (playable, viewed) or
**cleared** (won at least once). Whether a match is playable is recomputed from the saved progress every time the
Challenge list is shown, in this order:

1. The match must be at or below the player's rank (match rank ≤ current rank).
2. Matches with a "wins needed" of 0 (rank 6) need only the match named in cell 3 cleared. Every other match
   needs both named matches cleared (a 99 counts as cleared).
3. A match that passes becomes *new* if it was locked. A *new* match that is at or below the player's rank turns
   *seen* the first time the list is shown (the list is shown with that update on). A match is never locked again.

A cleared match counts towards its rank's **cleared count** (the number of cleared matches among those with the same
rank). The list shows each rank's count.

A new profile starts at rank 0 with every match locked, then the rule above runs, so matches 0 and 1 are playable.

## 4. Starting a match

When a match is started from the list the original records: the match number, its rank, the "wins needed", the
reward (dropped when the player already owns it), whether it was cleared before, and the rank's cleared count; then
builds the match:

- **Format, sets, games**: from cells 5, 7 and 8. The set count is the number of sets in the match; a 3-set match
  is won by taking 2 (a 1-set match by taking the set).
- **Court**: cell 6. When a match has a fixed court it is used as is. A match that rewards a court always has that court fixed. 99 draws from the bag (section 6).
- **Umpire**: when the match's reward is an umpire the player does not own yet, that umpire is the match's umpire;
  otherwise one is drawn from the bag (section 6).
- **Human side**: the human's own character and costume come from the character pick as in any other mode (the
  costumes offered are the ones the player owns, section 7), limited by the grade restriction when the row has
  one. In doubles the human picks a partner the same way; the partner is a computer player.
- **Computer players**: each opponent group fills one computer-player slot in the order the groups are listed, after
  the human side's slots. A computer player has its character, its costume (cell C), and a *match-setup word* of four
  bytes: **byte 0** the AI row (cell A, or cell E after a second loss), **byte 1** the handicap setting (cell D;
  none in the shipped table, so 0), **byte 2** the strategy (cell B, stored swapped as in section 2), **byte 3** 0.
  Everything else about the player comes from that row of the AI table exactly as in any other computer match; no
  Challenge-only AI code exists. The third byte is read once, at the match's first point, for a doubles team of two
  computer players (one time in five the placement ignores the byte); two humans have no AI.
- **Rules**: the human side's handicap (cell 10), fixed camera (cell 13) and shot markers off (cell 14) apply to the
  match when set and the match has not been made easier (section 5). Opponent handicaps (cell D) likewise.
- The match is started as an ordinary computer match with these arguments; when it ends the result is processed
  (section 8).

## 5. Losses make a match easier

Each match has a loss counter (0..99). Matches of ranks 0..5 count a loss every time the player does not win; rank 6's
matches do not count. The match's **help level** is the counter limited to 2, and 0 when the match is already cleared.

- Level 1 or more: the grade restriction, the human handicap, the fixed camera and the markers-off rule are all
  dropped for the match.
- Level 2: each opponent's AI row is replaced by that group's weak number (cell E), so the match is played against
  the same character one block down the AI table.
- The third loss of a not-yet-cleared match raises a one-shot flag that makes the next Challenge loading screen show
  the "don't give up" hint (section 11); showing it clears the flag.

The level is applied whenever the list is built, so a win (which clears the match) puts every rule back for replays.

## 6. Drawing a court or umpire at random

There is one pair of bags per mode (Free, Challenge, Training), one of 11 courts and one of 5 umpires, each with a
"used" mark per entry. A draw picks uniformly among the entries the player owns that are not used yet (the game's
random generator, high bits, modulo the count), marks it used and returns it. When no entry is left the marks are
cleared and the draw is repeated. When an umpire is newly unlocked, the bags are reset so that every other umpire is
marked used: the next random umpire is the new one. Entry 0 of the umpires, courts 0, 3 and 5 are owned from the start.

## 7. Unlockables

Items are numbered in one list of 72 (an unowned item is not recorded as anything else; a flag per item says owned).
The reward cells name an item by **category** (cell 11) and **index** (cell 12); item = first-of-category + index.

| category | first | count | what it unlocks |
|--:|--:|--:|---|
| 0 | 0 | 14 | the character and its costumes 0–3 |
| 1 | 14 | 14 | the character's costumes 5–8 |
| 2 | 28 | 5 | the umpire (announcer) |
| 3 | 33 | 11 | the court |
| 4 | 44 | 14 | the character's costume 4 |
| 5 | 58 | 14 | the character's costume 9 |

A costume number is selectable when its item is owned: 0–3 with the character, 4 by category 4, 5–8 by category 1,
9 by category 5. The character select lists costumes in the order 9, 4, 5, 6, 7, 8, 0, 1, 2, 3.

Owned at the start: Ashley, Cody (so their costumes 0–3), umpire 0, courts 0, 3 and 5. A new item recorded as owned
during a win also shows in the "unlocked" list. A reward already owned at the match's start is dropped from the
match (nothing is paid twice).

Which match unlocks what is the "rewards" column of 2.1 (66 matches, 66 rewards: 12 characters, 14 costume-4, 14 costume 5–8 and 14 costume-9 sets, 4 umpires and 8 courts).

## 8. After a match

Only a match played in Challenge mode is processed. The player's side is side 0.

**A loss** (or a match left unfinished is *not* a loss: no result is processed): the loss counter of that match goes
up by one (cap 99; ranks 0..5 only). Nothing else changes.

**A win**:
1. If the match was already cleared: nothing else happens.
2. Otherwise the match becomes cleared and then, in this order:
   - *Rank up*: if the player's rank is at or below the match's rank and the match is one with "wins needed" > 0:
     when the rank's cleared count (before this win) + 1 equals the wins needed, the player's rank becomes the
     match's rank + 1 (the original caps the rank at 7, never reached), with the "class up" message;
     otherwise, if the rank is at or below the match's, a "n more wins to rank up" message is shown, where n = wins
     needed − (cleared count + 1).
   - *Rewards*: every reward still unowned is recorded as owned, and listed on the result screen. An umpire reward
     also arranges that the next random umpire is the new one.
   - Matches of rank 6 (wins needed 0) have no rank messages. They are the ones that feed the career stats (tier) of
     the characters used; that scoring is out of this spec (follow-up research task).
3. A player's *tier* may rise (separate system, not specified here).

Replaying a cleared match changes nothing in the progress.

## 9. Saved progress

Everything Challenge mode keeps between sessions, by meaning: the player's rank; one state per match (66); one loss
counter per match; the owned flag of each item (72); for each of the three modes the "used" marks of the court and
umpire bags; one seen-bit set per loading hint (38 entries) plus the flag raised by the third loss; the player's tier
and, per character, the career stats (a played mark, a best score and a grade 0..5, 14 characters). The original
keeps all of it in its single save file. The remaster keeps it in its own save (`save_game`), one JSON file, with
nothing else needed from the disc.

## 10. Texts

- Each match's help line on the list is message (198 + match number) of the menu's message list: the 14 matches that
  introduce a character (0, 1, 2, 3, 11, 12, 13, 16, 18, 20, 24, 28, 29, 30) say "Meet <name>, <a short blurb>", the
  other 52 say "Review the match conditions on the left side of the screen." (read from the disc's message list at run time; the strings are not shipped).
- The first line of the list is "Welcome to Hot Shots Challenge! Defeat the slew of opponents that stand in your way
  as you aim for a higher class." and the page title is "Select a match."
- The match conditions panel names: the format, the number of sets and games ("1 set, 4 games"), the court and umpire,
  and the rules: "None.", "Handicap x1." / "Handicap x2.", "Beginners only" / "Up to Intermediate" / "Experts only",
  "Camera - same side", "Shot markers OFF."; it shows "Not set." for an unset cell.
- The status panels read "Current class. Indicates progress to date in Challenge Mode." and "Current tier. Improve it
  by defeating opponents on a higher tier."

## 11. Loading hints in Challenge and Training

The loading screen shows one hint of 38. A hint's *seen* mark has one bit per mode group: Free Match/Fun Time uses
bit 4, Challenge and Training share bit 2 (so a hint seen in one of them counts as seen in the other); bit 1 is set
for any hint ever shown. Each mode has two ordered lists:

| mode | first list | second list |
|---|---|---|
| Fun Time (ported already) | 1, 2, 3, 7 | 4, 5, 6, 11, 12, 13, 15, 28, 29, 30, 31, 35, 37 |
| Challenge | 1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 7 | 13–27, 30, 31, 35, 37 |
| Training | 34 | 1, 2, 3, 13, 17, 19, 20, 24 |

**Picking** (every mode): look at the entries of both lists not yet seen in this mode's bit. If every entry has
been seen: draw uniformly from both lists together (generator high bits, modulo the count). Else if the first list has
no unseen entry: draw uniformly from the unseen second-list entries. Else the first unseen entry of the first list,
in order.

**Challenge overrides** (applied to the pick in this order, each replacing the one before it):
1. Doubles match and hint 29 unseen: hint 29. Doubles match and hint 28 unseen: hint 28 (so 28 is shown before 29).
2. The third-loss flag is raised: hint 33; showing it clears the flag.
3. The player's rank is above 5 and hint 32 is unseen: hint 32.

Then, for every mode: if hint 0 is unseen in this mode, hint 0 is shown instead; showing hint 0 marks it seen in
all three bits. The chosen hint gets this mode's bit and bit 1.

The hints, by number (what each says): 0 welcome and the intuitive controls; 1 aiming with the left stick; 2 the
shot buttons; 3 the timing icons; 4 the two-bounce rule; 5 how points are counted; 6 serve rules and double faults;
7 counter shots against stronger opponents; 8 the three court surfaces; 9 aim for open court; 10 return to midcourt;
11 attack versus defensive shots; 12 the lob; 13 shot height; 14 rain; 15 costumed computer players rank higher;
16 mix up ball speeds; 17 backhands lose speed; 18 reaching far balls; 19 the smash marker; 20 fast and slow serves;
21 play styles; 22 stamina; 23 special shots; 24 stronger characters need precise timing; 25 the tier system;
26 replays; 27 the short-replay option; 28 court sizes in singles and doubles; 29 doubles teamwork; 30 Fun Time's
offbeat rules; 31 handicaps; 32 choosing announcers (the reward for finishing the last class); 33 "don't give up";
34 Training mode; 35 sweet-spot hits; 36 tie breaks in matches of three sets or more; 37 the server's advantage.
Fun Time's picker is `loading.rs`'s and unchanged.

## 12. Proposed split into F tasks

Menus are ours; match setup is exact. The Gauntlet (F7) run flow (a mode row on the main menu, a setup page, a
ladder page between matches, `take_result` after a match, one save) is reused as is.

- **F-a Challenge data and progress**: read the match table from the disc at run time, keep the progress of section 9
  (ranks, states, losses, items, bags) in `save_game`, with the availability, rank-up, reward and loss rules of
  sections 3–8 as pure functions tested on all 66 rows.
- **F-b Challenge match setup**: from a row and the progress to the match arguments (opponents, costume, setup word
  with the weak-number swap, court and umpire draws, sets/games, rules); tests that every row builds, the setup words
  of every row, and the bag draws. Verified by the existing AI-row tests; the slot-to-team layout in doubles checked
  against the running original over PINE.
- **F-c Challenge screens**: the main menu row, the list of matches by rank, the conditions panel, result/rank-up/unlock
  messages and the unlocked list, laid out for any aspect ratio, with HUD shots.
- **F-d Challenge and Training loading hints**: the lists, the picker and the overrides of section 11 in
  `loading.rs`, with unit tests of every override.
- **R tier and career stats** (research): the tier computation and the per-character stats of section 8 point 3.

## Open questions

none. Two things are read from code, not observed, and are checked in the port by the PINE run of the match-setup task, which also checks the doubles slot-to-team layout: the forced-level byte stays 0 in Challenge, and which characters count as beginner / intermediate for the grade rows (16, 24, 28, 30, 35, 36): use the character select's own grade, the same one the Challenge character pick shows.

# SPEC — Challenge Singles/Doubles choice (R19)

Behaviour of the original's Challenge match picker for the Special Class, in our own words. Sources: the match table
(`challenge.csv`, read as in R15's SPEC), and six screenshots of the original's own screens taken in F14's run
(Challenge list, card carousel, card choice page). No code, no addresses.

## 1. Where the choice exists

Only the **Special Class** (the 7th class tab, table rank 6) offers a format choice. Its 28 matches are 14 *cards*,
one per opponent character, each card holding two matches: a **Singles** match and a **Doubles** match.

- Card k (k = 0..13) holds table matches 38 + 2k (singles, the opponent in costume 4) and 39 + 2k (doubles, the same
  character in costume 9 plus a second computer player; some doubles rows set the pair's opening formation).
- Card order: Ashley, Cody, Jun, JJ, Suzuki, Momoko, Kaito, Carol, Big Chief, Gloria, Miranda, Kent, Lola, Will.
- Classes 1 to 6 (table ranks 0..5) have no choice: their matches are single rows with one fixed format, and no
  character appears as a singles/doubles twin there. They need no card choice.

## 2. The screens

1. **Card carousel.** The class tab shows "Special Class" and numbered dots 1..14. Cards are in a row, the centre card
   large, its neighbours smaller, left/right moves through them, with a double arrow toward the next card. Each card
   shows its number, the character, a "Victory" badge, and a **Match Rating** box with two lines, **Singles** and
   **Doubles**, each "NN pts". The prompt line reads "Select a match."
2. **Card choice page** (after choosing a card). Left: the match conditions for the *currently highlighted format*
   (title "Singles" or "Doubles", the opponent's portrait, name, tier word and play style, then Match "1 set, 6 games",
   Court, Items, Conditions rows). Right: the card, and two buttons, **Challenge at Singles** and **Challenge at
   Doubles**, each with its Match Rating. The highlighted button is bright, the other dim; moving the highlight swaps
   the left panel to that format's conditions. The prompt line reads "Review the match conditions on the left side of
   the screen."
3. Choosing a button goes to the ordinary character selection for that format (Singles: one pick; Doubles: you and a
   computer partner against two computer players), then the match.

## 3. Rules

- The two buttons start two different table matches, each with its own conditions, opponents and rewards: the
  Singles button starts 38 + 2k, the Doubles button 39 + 2k. Nothing is shared in the match itself.
- **Progress is per match, not per card.** Each of the two has its own state, loss counter and reward. The Doubles
  match needs the card's Singles match cleared (its table needs-cell names it); the next card's Singles match needs
  the previous card's Singles match cleared (not its Doubles). The Doubles of card k therefore never gates anything.
- Rewards: the Singles match gives the opponent's costume-4 item, the Doubles its costume-9 item (as in R15 section 2.1).
- A Doubles button whose match is locked is shown as locked (dim, unselectable).
- The Match Rating of a button is the best Match Rating (0..100 pts, the end-of-match Stats number) kept for that
  format of that card.

## 4. What our port changes

Our list shows each table row as a row of its own. For the Special Class, group rows into the 14 cards above and
add the choice page; the underlying match numbers, progress rules and match start stay as they are. The look is ours
to design (menus need not match), the grouping, the gating and the choice are the behaviour.

## Open questions

- What the "Victory" badge on a card means (both formats cleared, or the Singles match only): every card seen was
  fully cleared, so the two cannot be told apart.
- Whether the rating on a button is kept per card and format, or derived from the career table: the three cards seen
  differ between their two lines (Cody 67/60, Suzuki 71/54, Momoko 79/51), so it is per format, but where it is
  stored was not read from the original.
- What an unplayed button shows in place of "NN pts", and what a locked card looks like: the saved game used was
  fully cleared.

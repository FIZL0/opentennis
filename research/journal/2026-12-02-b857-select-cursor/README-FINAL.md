# B857 Character select: the cursor stays put and moves on after each pick

## What changed

- `crates/hst/src/play/main_menu/com_join.rs`: `drop_added_com` (○ while picking for a computer 1P just added) now
  leaves 1P's cursor up on that card (`card_hover = Some(p)`), which is "Add CPU" again. It no longer vanishes after a
  back press.
- New `Menu::card_after_pick(p, dev)`: once 1P readies a pick for slot p (its own or a computer player's), the cursor
  goes up onto the next player card, (p+1) wrapping to the first. It only does this on the local select where 1P works
  the cards. It does not fire when another pick opened for 1P at once (a computer added on the controllers screen that
  1P picks for next, B216/B572), since the cards would otherwise steal those presses.
- `crates/hst/src/play/main_menu/menu_chars_step.rs`: `card_after_pick` is called from the ready branch of `chars_press`.
  On the cards, when 1P's own pick is in, ○ and ↓ now leave the cards and act as they do on 1P's grid: ○ undoes the
  pick, ↓ goes to the "Ready to play?" strip. The B355/B385 back-undo and the ↓ to the strip therefore still work in
  one press. Before, ○ and ↓ on the cards only went back down to the grid.
- Tests: `tests/com_join.rs` updated (`p1_adds_a_computer_on_an_open_card`, `ready_people_stay_on_their_own_cards`) and
  new `picks_move_the_cursor_on_and_back_keeps_it`. `tools/check.sh -p hst main_menu`: 564 passed.

## Not verified / not 1:1

- Front-end is ours to design (PLAN.md), so there was nothing to compare with the original.
- Not checked on screen in a running build; menu tests only.
- Reading of "adds a CPU": adding still opens the computer's pick for 1P (B828a). The cursor moves on when that pick is
  made, since the CPU's pick counts as "picks a character". When every pick is in, the screen goes to "Ready to play?"
  as before, and nothing moves up on the cards.
- ○ on the cards with 1P's pick in now undoes the pick, instead of only going down to the grid.
- With a human still picking on the next card, the cursor still goes onto that card.

# B881: local select, Remove is □ on the added computer

Task: on the local character select, after 1P adds a computer player on an open "Add CPU" card (B828a) and is
picking for it, Remove used to be ○. Now □ (Tab on keyboard) removes it. This makes Remove □ on every screen,
as B880 did for the online lobby and My packs.

## Changes

- `crates/hst/src/play/main_menu/card_remove.rs`: `remove_step` first checks the new `added_com_target(dev)`
  (on the select, 1P not up on the cards, nothing carried, the computer 1P added and still picks for). On □ it
  calls `drop_added_com`: the slot is open again, the cursor stays on that card, leave sound.
- `crates/hst/src/play/main_menu/legend.rs`: while picking for the added computer the legend shows □ Remove (in
  place of □ Singles / Doubles, which □ no longer does there) and ○ is labelled Back.
- ○ still backs out of the add (takes the computer off). Kept on purpose: falling through to the old ○ path would
  undo 1P's own pick while the added computer stays held. Going back up onto the card would leave an unpicked
  computer that □ cannot remove from the card (card removal needs a ready pick).
- `crates/hst/src/play/main_menu/tests/com_join.rs`: `p1_adds_a_computer_on_an_open_card` checks the legend (□
  Remove, ○ Back, no other □ action) and removes 3P's computer with □ (mode stays doubles).
- Check: `tools/check.sh -p hst main_menu`: 585 passed.

## Not verified / not 1:1

- The front-end is ours to design (PLAN.md), so there is nothing to verify against the original.
- No screenshot of the legend was taken.

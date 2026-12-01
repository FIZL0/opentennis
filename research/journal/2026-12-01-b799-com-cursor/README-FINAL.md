# B799: local character select, computer cursor roams without changing the card

Date: 2026-12-01. User report: a computer player's card was filled just by moving the cursor over its faces.

## What changed

- Once a human is Ready, their cursor moves on to the next free computer slot's grid, as before. It now roams that grid without touching the computer's card.
- The card (character, costume, hand) changes only when the player presses the confirm button (✕ or A) on a face. That picks and readies the face, as ✕ did before. The back button (○ or B) steps back as before.
- The card starts on its suggested pick: the last pick readied, carried over, or the automatic pick once every human is ready. So a confirm press straight away keeps that pick, as before.
- Mouse and touch: hovering a face in a computer's column moves only the cursor. A click or tap picks it.
- While the cursor is off the card's own face, L1/R1 (costume) and Select (hand) set the cursor's costume and hand, and the card's costume and hand pills show the cursor's (what confirm will set); the thumbnail, name and stats stay the card's. So a computer on Random can still pick its costume (difficulty) before confirm (F6). On the card's own face they change the card, as before. (Spec review: a first version ignored them off the card's face, which broke F6; fixed.)
- The legend's Favorite and Character hints, and the L2/R2 section-end dimming, follow the cursor.

## Code

- New module: the computer cursor, kept apart from the card. It is swapped into the card's place for one press.
- New test, moving over faces leaves the computer card alone, covering keys and mouse hover and click.
- Two existing tests updated to the new behaviour: an open seat is a computer card, and a custom page picks a mod.
- Check: the main menu tests pass (414).

## Shot

A menu shot with the computer select open, after keys right, right, down. The 2P cursor tag sits on a face in the second row, while the 2P card still shows Ashley; its pills show the cursor's costume and hand with key caps. Images in context/b799/ (roam.png, roam2.png), not committed.

## Not verified / not 1:1

- The front-end is ours to design (PLAN.md), so no comparison with the original is needed. The original's select has no free-roaming computer cursor.
- While the cursor is off the card's face, the pills draw from a copy of the menu with the cursor in the card's place (a clone per frame, only then); not profiled, no hitch seen.
- The column footer ("2 of 15 in Hot Shots Tennis") still counts the card's tile, not the cursor's, while the cursor is away.
- The 3D preview and the card stats show the card throughout. This is intended.
- Online lobbies and the Tournament and Challenge (contest) selects are unchanged. The computer cursor applies only to the local select.

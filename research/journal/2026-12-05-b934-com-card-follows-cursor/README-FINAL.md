# B934: the COM card follows its cursor

## Problem

On the local character select (Just me, Singles), player 1 swaps hands (Select), readies and picks for the
computer player (2P). The COM cursor then sits on Random '?', but 2P's card still shows Sonia: her 3D model,
name, stats and "COM - Tier IV". Only the costume pill ("Random") and the hand pill ("Hand ?") follow the cursor.

## Cause

- Since B799 the computer's card keeps its own pick until ✕ is pressed, while the COM cursor roams freely.
- The pills and the footer already read the cursor's view (`cursor_view`).
- The header name and rank line, the thumbnail (3D model or '?' tile), the name, play style and grades in
  `roster.rs` `column` still read the card's pick.
- `previews.rs` drew the 3D model from the card's pick and mirrored it by the card's hand.
- The hand swap is not needed to trigger it. It is only one of the steps in the report.

## Fix

- New `roster::card_face(m, p)`: the select with the COM cursor in the card's place. Otherwise the menu is used as is.
- `column` uses `card_face` for the header name, the COM rank line, the thumbnail (Random '?' tile or 3D),
  the name, the style and the grades.
- `previews.rs`: new `card_key` and `card_swap`, both derived from `card_face`. They pick the 3D card's
  character and mirroring, the bake queue's hovered key, and the stress-run check.
- The card's own pick still changes only on ✕.

## Check

- Test `roster::tests::a_com_card_face_follows_its_cursor` (`crates/hst/src/play/main_menu/roster/tests.rs`).
  It swaps hands, readies, adds the COM and moves the cursor onto Random. It asserts:
  - no 3D preview quad on 2P's thumbnail, and the '?' tile is there;
  - the face is Random.
  Moved onto another character, the face and the 3D key are that character. Select there flips the face's
  hand and the 3D mirror, not the card's.
- Before (main's code, test cut at the Random checks): fails with "no 3D character on 2P's thumbnail while it
  hovers Random" (`context/b934/before.txt`).
- After: passes. `tools/check.sh -p hst main_menu` gives 663 passed; `roster` alone gives 17 passed.
- Reproduced by the menu test of the reported steps, not by the reporter's recording.
- Recording replay (`HST_REPLAY` of the reporter's .hstrec, build dc48082) diverged on this build. Its first
  match started about 40 s in, where the recording's began at about 140 s. The replay ended at about 617 s of
  game time, where the recording runs to 697 s. So it never reached the reported moment (about 690 s), and
  neither the before nor the after replay could show the card.

## Not verified / not 1:1

- The reporter's recording could not confirm the fix: the cross-build replay diverges (see Check).
- No live screenshot of the fixed card was taken (unattended run). The menu test checks the drawn quads instead.
- The front-end is ours to design (PLAN.md, menus); there is no original to match here.

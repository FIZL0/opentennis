# B1097 PAL disc: picked doubles partner plays in place of another character

## Summary

- Reported: on the European (PAL) disc, in doubles, the partner picked at character select is not the one who walks on court; a different character plays.
- Not reproduced. Every check below shows the picked partner on court on the European disc, the same as on the US disc.
- No game code changed. One regression test added (see Test).

## What was checked

1. Disc data. Every character file (PC/PCnnCcc.XB, costume 00 for all 14 characters) is byte-identical between the US disc and the European disc (SCES-54535). PCDATA (TParam/AI tables) and the Challenge table archive (MENU/MENU30C.XB) are identical too. The European disc differs only in menu art/text archives (per-language copies .XB1..XBA) and the program files. So there is no different roster order or character numbering on the European disc.
2. Code path. The select's launch flags put seats 1P, 2P, 3P, 4P on match players 0, 2, 1, 3 (`Menu::args` in crates/hst/src/play/main_menu/menu_match.rs). The match's pads use the same order (`Pads::slot_of`). Nothing on that path depends on the release. Character bodies load by number from the disc (`load_disc`).
3. Same match on both discs. `--chars 6,0,3,9` doubles rendered on the US disc and the European disc (also the European disc with `--match-hz 50`): same four characters, same teams. Screenshots: context/b1097/us.png, context/b1097/eu.png, context/b1097/eu50.png.
4. End to end through the real select on the European disc (HST_MENU=chars, scripted keys): 1P Kaito, 2P partner Big Chief, 3P Will, 4P CPU filled (Will costume 2). The match starts with Kaito and Big Chief on the near end (A Team) and the two Wills across the net. Screenshots: context/b1097/menu-eu2/ and context/b1097/menu-eu3/; context/b1097/k_cmp.png compares Kaito on the select card and on court.

## Test

- New file crates/hst-play/src/play/doubles_line_up_tests.rs, test `a_doubles_match_starts_with_the_picked_partner_on_every_disc`.
- US disc: picks 1P Kaito, 2P Big Chief, 3P Kent, 4P Will. Expects characters [3, 9, 7, 11] for match players 0..3, 1P and its partner on the same end, Will left-handed.
- European disc: same setup must give the same characters, ends, hands and loaded bodies (joint and motion counts).
- Passes on main's code too. It guards against the reported symptom; it cannot show the bug, since none was found to show.
- Skips when the European disc is not present. Runs about 14 s.

## Not verified / not 1:1

- (a) The bug itself could not be reproduced. If it still happens on a European disc, please try a doubles match and note which picks and mode were used. Cases not covered by these checks:
  - online doubles;
  - the Doubles cup/tournament;
  - a second human picking the partner with a gamepad;
  - Random picks;
  - mod characters;
  - the European disc used as "Base Disc" beside a US disc.
- (b) Nothing was compared against the original game. The front-end does not have to match it, and the match checks above compare our two discs with each other, not with a PINE recording.

# B1090b: tournament setup at Menu Size 150%

## Problem

At big Menu Sizes the "Who's playing?" page goes narrow: one list holds the names, then "+ Add name", then the rule rows (Matches, Singles, Courts, Final On, ...) and Draw.

- The empty-list hint "Add a name for everyone playing." was placed at a y that counted only the people rows, so it landed on the first rule row (Matches/Singles). Its fit check used the bottom of the page, not the bottom of the list above the "0 players" count line.
- The open rule dropdown (`options::drop_box`) was bounded by the whole page height. In the narrow layout it ran down over the count line at the foot.

## Change

`crates/hst/src/play/main_menu/tour_screen.rs`, `setup()`:

- The hint goes under every row of the list column (in the narrow layout that includes the rules and Draw). It is drawn only if it fits above the list's bottom (y + 34 + room); otherwise it is dropped.
- The dropdown is bounded by the same list bottom. Narrow, it stops above the count line. Wide, nothing changes (room = h - 34).

## Test

New test `empty_setup_hint_and_footer_stay_clear` in `crates/hst/src/play/main_menu/tests/tour_setup.rs`. It covers 16:9, 4:3, 21:9 and phone portrait at Menu Size 100, 120 and 150, with the cursor on every line and every rule's list opened in the narrow layout.

- Before the fix it failed on the hint: `1.7777778 1.5 on Saved(3): outlined words [92.3, 281.4, 13.0, 19.5] on a rule row`.
- With only the hint fixed it failed on the footer: `1.7777778 1.5 Courts: the list (342.6) covers the foot's count (339.8)`.
- With the fix both pass.

## Shots

`tools/shot.sh`, `menu_size = 150`, `HST_MENU=tour-empty`, cursor on Courts with its list opened. Files are in `context/b1090b/` (git-ignored):

- `wide-open.png` (1920x1080) and `43-open.png` (1440x1080)
- `*-rules.png` and `*-end.png`

The list now opens above Courts. The "0 players · 2-player cup · 2 byes" line stays visible, and no hint sits over a rule. At 150% the list scrolls, so the hint is left out there. There is no before shot; the user's photo and the failing test are the before.

Not 1:1: none. This is a front-end screen, ours to design.

## Seen, not this task

The user's photo showed the Courts dropdown choices as "Review the match conditions on..." instead of court names. Here the names read correctly from the US disc. Filed as follow-up B1095: the court choices show the wrong text on the user's machine.

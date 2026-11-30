# F21: Challenge screens on narrow windows

Task F21: the Challenge list and pick pages show the full match conditions panel on narrow and portrait views, not a
one-line summary, and every Challenge page is checked at 4:3, 16:9, 21:9 and a tall phone shape.
The code is in `crates/hst/src/play/main_menu/challenge_screen.rs`; the layout follows F13.

## Finding

At the default Menu Size the menu view is never narrower than 640 units (a tall window only adds height). F13's narrow
branch (area under 560 wide) therefore only showed with a Menu Size above 100 %: phones' Auto size goes to 130 %, the
desktop setting to 150 %. The shots were taken with a scratch `HST_DATA` folder holding a `settings.txt` with
`menu_size = 130` or `150` (`context/f21/data130`, `data150`; `data100` is empty).

## Change

- The one-line summary is gone. The list and pick pages pick one of three layouts:
  - (a) wide area (at least 560 wide and 340 tall): the column with the conditions panel beside it, as before;
  - (b) narrow or portrait view with room: the column with the full panel under it, using the window's whole height
    (a tall window's letterbox included), the stack centred down the room. The panel is always 330 tall, room for four help lines (spec review: a squeezed panel had cut the hint to one line); the list keeps
    at least its first three rows;
  - (c) otherwise (a short narrow view, such as 4:3 at 150 %, or a view too short, such as 21:9 at 130 or 150 %, where
    the panel ran into the button legend): the wide page laid out at least 600 by 340 and drawn smaller about the top
    centre of the area, with taps scaled the same way.
- The result page's box leaves room on its left for the pointer hand, which was cut off at 4:3 at 130 and 150 %.

## Tests

`tools/check.sh -p hst challenge_screen_panel_on_every_shape`: the panel face is drawn, nothing is drawn or tappable
past the view, on 5 view shapes times the list and pick pages.

## Shots

- `context/f21/run1` (before, default size) and `run2` (before, 130 and 150 %).
- `context/f21/run7` (after): list, pick, win and loss at 4:3 1024x768, 16:9 1280x720, 21:9 1680x720 and phone 390x844,
  each at Menu Size 100, 130 and 150 %. Contact sheets are `sheet-*.png` in the same folder.
- All checked: nothing cut off, overlapping or stretched.

## Not verified / not 1:1

1. Menus are ours, not 1:1 (PLAN.md), so nothing is compared against the original.
2. The disc's help line for match 7 says "Review the match conditions on the left side of the screen". In the stacked
   phone layout the panel sits under the list, so that wording does not fit there. It is the disc's own text and was
   left as it is.
3. Phone shots were taken in a desktop window of phone shape, not on a touch phone. Touch Auto Menu Size is reproduced
   through the 130 % setting.

# B1090a — Courts dropdown showed help text instead of court names; value cut short

## Reproduced

Yes. A 150% Menu Size, 1080p `--shot` of the tournament setup on the European disc (SCES-54535) showed the Courts dropdown listing a help line four times and set-count words instead of courts, as in the user's photo. On the US disc the names were right. The Courts value read "Random each ro..." on both discs.

## Cause 1: the European menu text table is offset (not menu size)

The European disc's menu text table has 850 entries; the US one has 830. The European disc words its memory-card messages over 20 more entries. From entry 184 on, every entry sits exactly 20 later. Checked against the US table: same positions for every entry the menus read, though some words differ (one umpire renamed, help lines reworded).

The menus read courts at 276+2c, umpires at 669+2u, the Local/Settings/mode lines at 188/190/192, and help lines from 198. All of these are at or past 184, so on the European disc all of them were wrong: the court strip, the pause screen venue and the umpire names as well as this dropdown.

Fix: `disc_text::messages` removes the 20 extra entries just before entry 184 when the table has 850 entries (`aligned`). Detection is by length, not by the disc's serial, because the menus read the disc's own table even when the US disc lends its data (M174).

## Cause 2: value pill too narrow at 150%

The tournament rule rows (`options::drop_row`) and the Settings dropdown rows gave the value pill a fixed width of 130 or 200, capped at 40% of the row. At 150% the narrow page cut "Random each round".

New `fit_value` widens the pill leftwards to fit the value whole, as far as the label stays whole. It is never narrower than before. It applies only to dropdown rows on the Settings page; stepper rows are unchanged.

## Tests

- `disc_text`: `the_european_table_lines_up_with_the_us_one` (European fixture, skipped without it), `only_the_european_length_is_moved`
- `tour_setup`: `the_courts_dropdown_lists_the_courts` (Courts and Final On list Random, then the 11 court names; same on both discs)
- `options`: `a_dropdown_pill_fits_its_value_where_the_row_has_room`

All pass.

## Shots (scratch in context/ only)

- European disc, 150%, 1080p tournament setup: the dropdown lists North Academy Grounds, Aloha Beach Tennis Court, and the rest. The Courts pill reads "Random each round" whole.
- US disc: identical.
- Settings > Graphics Preset dropdown: fine.

## Not verified / not 1:1

- Other European-disc screens that read the table (court select, pause venue, umpire select, challenge help lines) were not shot. They read the same realigned table and are covered by the `disc_text` test only.
- Entries before 184 (memory-card messages) stay in the European disc's own order. The menus read none of them.
- Tables of other unexpected lengths (other regions or languages) are left as they are.
- The front-end is ours, so there is no original to compare against.

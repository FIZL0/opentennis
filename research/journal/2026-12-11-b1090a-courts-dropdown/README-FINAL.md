# B1090a: Courts dropdown at Menu Size 150%

## Problem

At Menu Size 150% the tournament setup's Courts dropdown showed the wrong rows. The list read "Review the match conditions on..." four times and "1 set, 2 sets," where the court names belong. The Courts value was also cut to "Random each ro...", though the row had room for it.

Two causes:

1. **Wrong court names (European disc).** The European disc's menu text table has 20 more entries than the US one, so every entry the menus read sat 20 places later. Main already fixes this (task B1094: `disc_text::table_shift` and `at_us_places`). The earlier wip (`wip/B1090a`, timed out 2026-12-10) had its own realignment; it was dropped in favour of B1094's. Only its test was kept.
2. **Value cut.** Dropdown value pills had a fixed width (130 or 200 px, capped at 40% of the row), so a long value like "Random each round" was truncated.

## Change

`options::fit_value` (new): widens a dropdown's value pill leftwards so the value shows whole, as far as the row's label stays whole. It never gets narrower than before.

It is used by `options::drop_row` (the tournament rule rows) and by the Settings page dropdown rows (`page_layout`). So it covers every menu size and every Settings dropdown. Stepper rows are unchanged.

## Test

- `tour_setup::the_courts_dropdown_lists_the_courts`: Courts and Final On list "Random" and then the 11 court names, read from the disc. On the European disc it gives the same list; it is skipped without that fixture.
- `options::a_dropdown_pill_fits_its_value_where_the_row_has_room`.
- `tools/check.sh -p hst main_menu`: 914 passed.

## Shots

Before and after, `tools/shot.sh` with the US disc, `menu_size = 150`, 1920x1080, `HST_MENU=tour-setup`, `HST_KEYS` 10x ArrowDown then Enter, `--shot-at 15`. Files are in `context/b1090a/` (git-ignored):

- `before-open.png`: Courts value "Random each ro...". The list already named the courts (North Academy Grounds, Aloha Beach Tennis Court, ...).
- `after-open.png`: "Random each round" shows whole.
- `after-eu-open.png` (European disc, SCES-54535): the same list with court names.

## Not verified

- Settings dropdowns at 150% were not re-shot this session. An earlier attempt shot Graphics Preset fine; it is the same code path and the unit test covers it.
- The user's own machine was not tried. Its photo's wrong names came from the European table, which B1094 fixed.
- The front-end is ours to design, so there is no original to compare against.

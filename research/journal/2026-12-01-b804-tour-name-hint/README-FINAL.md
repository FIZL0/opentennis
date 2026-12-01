# B804 Tournament character select: no change-name hint

The Tournament's character select showed the change-name hint ("Name" with Start/N), though the cup's entrants are already named. Start there begins the match, and the select already ignored the name press.

## Fix
- New `Menu::name_hint()` in `crates/hst/src/play/main_menu/names.rs`: false while a cup's select is up (`tour_card_name` is Some). Other modes are unchanged.
- It gates the legend's "Name" entry on the Chars screen and on the Confirm strip (`legend.rs`), and the seat band's Name pill (`roster.rs`, `naming`).

## Test
- `no_name_hint_on_the_cups_select` in `tour.rs`: the legend has no Name act on the cup's select, and has it once the pick is cleared.
- `tools/check.sh -p hst main_menu`: 386 passed.

## Check
- `HST_MENU=tour-pick`: no Name pill on Dad's band, no Name in the bottom legend.
- `HST_MENU=chars`: the 1P band shows "N Name", and the legend shows "N Name".
- Shots are in `context/b804/` (not committed).

## Not verified / not 1:1
none (the front-end is ours to design; there is no original to match).

A tap or click on the seat's name on the cup's select still goes to the existing tap handler. This task did not change it.

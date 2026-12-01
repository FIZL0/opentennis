# B801a — Tournament setup starts from the saved names

The Who's playing? page lists the saved player names (`names.rs`, the same list as the player card's picker and
Settings, most recently picked first) that aren't in the cup yet as `+ NAME` rows, between the name lines and
`+ Add name`, at most 8 (`SAVED_ROWS`). Enter on one adds that person onto the first Computer line and moves the name to
the top of the saved list; the cursor stays on the saved rows (the next one slides up). A name typed on `+ Add name`
(or a rename of a person's line) is also saved at the top of the list, written to `names.txt` by `names::persist`.

- `Names::remember` / `Names::unpicked` (names.rs), `Line::Saved`, `Menu::tour_saved`, `tour_pick_saved` (tour.rs),
  the row drawn like `+ Add name` (tour_screen.rs); help text says "Pick a saved name, or type a new one".
- Test: `names::tests::the_tournament_setup_lists_saved_names_and_saves_a_typed_one`.
- Shot: `HST_MENU=tour-setup tools/shot.sh` (sample saves Dad, Kim, Robin, Jo; Dad is entered so only the rest show).

## Not verified / not 1:1

- Front-end screen, ours to design (PLAN.md); nothing to check against the original.
- Saved names keep the player card's 6-character limit, so a longer tournament name (up to 12) is saved shortened.
- Only the 8 most recent unpicked saved names are listed, to keep the rules in reach; older ones are typed again.

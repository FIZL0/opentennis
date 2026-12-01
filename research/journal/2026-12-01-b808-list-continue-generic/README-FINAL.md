# B808 List menu: Continue card and panel no longer name the saved match

**Result: done.** The old list-style main menu (`HST_MAIN_STYLE=list`) now describes Continue the same generic way
the Clubhouse tile does. It no longer shows the saved players or score.

## Before
The list menu's Continue card and its side panel named the saved match: the players, and the score in the panel's
picture. The Clubhouse tile already said only "Pick up where you left off" and the saved count.

## What changed
- `crates/hst/src/play/main_menu/home.rs`
  - The card's line is now the Clubhouse tile's own line, `clubhouse::continue_tagline` (made `pub(super)`):
    "Pick up where you left off" for one save, "N saved matches to pick up" for more.
  - The panel's words come from a new `continue_words(n)`: "Pick up a saved match where you left it, as it stood: same
    players, court and umpire." When there is more than one save, it adds "N matches are saved: Continue lists them all."
  - The panel's picture no longer shows the two faces and the scoreboard. It shows the saved count in big type ("1" over
    "saved match"), under the newest save's Ready or refusal chip.
  - The facts (Mode, Court, Saved ago) stay. They name neither players nor score.
- `crates/hst/src/play/main_menu/continue_screen.rs`
  - Removed `save_line`, `mini_board` and the SERVE colour. Only that picture used them, so they were dead code.
  - The module's `lines` test now checks `save_players` instead.
- Test: `home.rs` `continue_is_generic`.

## Check
A screenshot of `HST_MAIN_STYLE=list HST_MENU=main` (`context/b806/list.png`, not copied here) shows the card reading
"Pick up where you left off" and the panel reading "1 saved match".

## Review
A spec review of the first draft found that it had dropped the Court fact. The Court line is back.

## Not verified / not 1:1
None. The menu is ours to design, and there is no original to match.

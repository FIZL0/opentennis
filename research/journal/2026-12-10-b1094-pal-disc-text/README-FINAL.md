# B1094: European disc menu text

## Task

On the European disc (SCES-54535) the pause screen showed "Umpire Miranda's Costume" where the umpire's name goes, and a wrong line where the court name goes. The main menus read the wrong entries too.

## Cause

`crates/hst/src/play/main_menu/disc_text.rs` reads the menu text table (message0.dat) at US entry indices: Local 188, Settings 190, mode 192, Challenge help 198+, courts 276+2c, umpires 669+2u. The European table is laid out differently, so those indices land on other lines.

## Finding

Dumping both tables (US 830 entries, European 850) showed the European table has 20 more memory-card lines ahead of the menu entries. Every entry the menus read sits exactly 20 places later: the Local, Settings and mode lines, all 11 courts' two-line names, all 5 umpires, and the Challenge help lines. The wording differs in places (European names such as "Meet Yelena" and "Umpire Kaori"), which is the disc's own text.

## What changed

- `crates/hst/src/play/main_menu/disc_text.rs`: new `table_shift` per release (US 0, Europe 20, Japan none). `at_us_places` drops the 20 extra entries just before the Local line, so every US index reads the right entry. The entries before Local are emptied; no caller reads them, so they can never show wrong text. A disc with no known shift, or a table too short for it, gets the existing fallback (our own words).
- New test `each_disc_reads_the_menus_entries` with US and European fixtures. It failed on main ("Europe Local: " came back empty) and passes with the fix.
- `the_japanese_disc_reads_the_fallback` and `challenge_screen_help_lines` still pass.
- No change to `pause.rs`: its venue, court and umpire names, and the challenge help, keep using US indices, and the shift is applied underneath them.

## Checked

- Before and after `tools/shot.sh` pause shots on the European disc (`HST_PAUSE=6 --play --court 2`). Before: a "Review the match conditions…" line and "Umpire Miranda's Costume". After: "Aloha Beach Tennis Court" and "Umpire Anna". Shots are in `context/b1094/` (git-ignored, not committed).

## Not verified / not 1:1

- Other European languages are not checked. If the disc offers French, German or other menu text in other archives, those are not read; only MENU00B.XB0 (English) is read, same as before.
- The menus' front-end text is otherwise unverified on PAL, beyond the entries listed above.

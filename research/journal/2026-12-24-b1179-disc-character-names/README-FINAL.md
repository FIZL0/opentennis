# B1179: character names from each disc

## Task

Character names were a fixed US list: `CHAR_NAMES` in `crates/hst/src/play/main_menu.rs` and `CHARACTERS` in `crates/hst-play/src/play/match_stats/plate.rs`. So the European disc (SCES-54535, Everybody's Tennis) still said Ashley, Cody, Big Chief and Kent, and the Japanese disc (SCPS-15113) showed the US names too.

## Why M171's check missed it

M171 (crossplay) said each disc keeps its own voices and text. Its proof was US-to-JP synctest and rollback runs of a match. Nothing looked at a name on screen. The names never came from the disc at all (a compiled-in US list), so no disc's text could reach them.

## Reproduction

- Before (main's code, binary built before this branch): `tools/shot.sh` of character select on the European disc (`HST_ISO=fixtures/discs/SCES-54535.iso HST_MENU=roster1`, six KeyA presses to move 1P onto the first character). The card read "Ashley". Shot: `context/b1179/before-eu-ashley.png`.
- The check fails on main: the European disc's own select names this character Yelena, ours said Ashley. After the fix the same shot reads Yelena.
- Original European disc in PCSX2 (fresh play data, Tennis with Everybody, Singles, COM): the same character is "Yelena", the next one "Yuki". Shot: `context/b1179/original-eu-select.png`.
- Original Japanese disc: select shows エレノア in katakana. Shot: `context/b1179/original-jp-select.png`.
- On a fresh save only three characters are unlocked on both discs.

## Finding

- US and European: the menu text table (`message0.dat` in `MENU/MENU00B.XB0`) lists the 14 select names in order. The European table has them 20 entries later, the same 20 extra memory-card lines B1094 found. The same names also appear once every other entry earlier in the table, in the costume list. The reader checks that both lists agree, so no other line can name a character.
- European names, in order: Yelena, Yuki, Jun, Kaito, Momoko, JJ, Carol, Rock Bull, Miranda, Ryu, Lola, Will, Gloria, Suzuki. So Ashley becomes Yelena, Cody becomes Yuki, Big Chief becomes Rock Bull, Kent becomes Ryu.
- Japanese: there is no text table. The menu overlay (`ZZBIN/MENU.BIN`) keeps the select names in Shift-JIS katakana: エレノア, ユウキ, ジュン, カイト, モモコ, ＪＪ, キャロル, ロック・ブル, ミランダ, リュウ, ローラ, ウィル, グロリア, スズキ. Its location is in `hst_data::exe`'s Japanese layout, next to the grades.
- `TParam.csv`'s name column is the same katakana on all three discs, so it cannot be used.

## What changed

- `crates/hst-data/src/names.rs` (new): the one source. `read(iso)` gives the disc's own names, always from the player's own disc (`read_disc`), never from a host's or a lending disc's data. `load(path)` sets `SHOWN` (once per disc image) in the letters the screens draw. `SHOWN` derefs to the 14 names; it is the US list before any disc is loaded, or when a disc's names cannot be read.
- `crates/hst-data/src/exe.rs`: `Menu::names()` returns the Japanese overlay's list.
- `crates/hst/src/play/main_menu.rs`: `CHAR_NAMES` is now that shared source. Every menu screen that names a character uses it unchanged.
- `crates/hst/src/play/main_menu/setup.rs`: `read_text` loads the disc's names.
- `crates/hst-play/src/play/match_stats/plate.rs`: the stats board uses the same source, and loads it for a match started without the menus.
- Japanese names are spelled in Latin letters (Hepburn, no long marks): Erenoa, Yuki, Jun, Kaito, Momoko, JJ, Kyaroru, Rokku Buru, Miranda, Ryu, Rora, Wiru, Guroria, Suzuki. The menus' letter sheet has no kana, and adding them would grow the memory-tuned baked sheet a lot. Follow-up B1180 draws them in katakana.

## Checked

- Tests in `hst_data::names`, each skipped without the fixture discs (`hst_data::fixture`):
  - `each_disc_names_its_own_characters`: US list unchanged, European list, Japanese katakana.
  - `shown_follows_the_loaded_disc`.
  - `katakana_reads_in_latin_letters`.
  - `shift_jis_names_decode`.
  All pass.
- `tools/check.sh -p hst`: 1048 tests pass.
- After shots, same command: the European disc reads "Yelena" (`context/b1179/after-SCES-54535.png`). The Japanese disc reads "Erenoa" (`context/b1179/after-SCPS-15113.png`).

## Not verified / not 1:1

- Japanese names show in Latin letters (Erenoa, Kyaroru and so on), not the original's katakana. The menus cannot draw kana yet (B1180).
- Only the first two European names (Yelena, Yuki) were seen on the original's select screen, and only one Japanese name (エレノア). The rest come from the same disc list and are checked by the test, not by eye.
- Only the European disc's English text is read (`MENU00B.XB0`). Other European languages are not checked, in case the select renames characters in them.
- Saved player stats that keep a character's name as text will list a disc character under each disc's name if the player switches discs.
- The before shot used a release binary built before this branch, not one built from main's head. The name list it showed was unchanged on main.

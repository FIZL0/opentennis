# B1180: Japanese disc, character names in katakana

## Task

B1179 read the names from the Japanese disc in katakana but showed them in Latin letters (Erenoa, Kaito), because the menus' letter sheet had no kana. The disc's own select writes エレノア, カイト. This task makes the menus and the stats board draw the katakana.

## Reproduction

- Test `hst-data` `names::tests::shown_follows_the_loaded_disc`, with its Japanese-disc expectation changed to the katakana, failed on main's code: `left: ["Erenoa", "Yuki", "Kyaroru", "Wiru"]  right: ["エレノア", "ユウキ", "キャロル", "ウィル"]`. Output: `context/b1180/run1/before-test.txt`.
- Before shot, binary built from main's code: `HST_BIN=context/b1180/hst-before HST_ISO=fixtures/discs/SCPS-15113.iso HST_MENU=roster1 tools/shot.sh …`. The 1P card reads "Kaito". Shot: `context/b1180/before-jp-crop.png`.

## What changed

- Fonts: `crates/hst/assets/fonts/MPLUSRounded1c-Bold-Kana.ttf` and `-ExtraBold-Kana.ttf`. They are subsets of the full M PLUS Rounded 1c Bold and ExtraBold from Google Fonts (OFL 1.1, no reserved font name; same OFL.txt). They keep U+30A1–30F6 (all katakana, including the small ones and ヴ), ・ and ー: 88 letters, about 18 KB each. Our existing subsets have no kana. Made with fontTools `pyftsubset --unicodes=U+30A1-30F6,U+30FB,U+30FC --layout-features=kern --no-hinting --desubroutinize`.
- `hst-data` names: `load` keeps the disc's own words. The Latin spelling (`latin`) and its test are gone. New: `kana()` (the shown names hold katakana) and `is_kana(c)`.
- `menu_art` `text_path`: a letter the font lacks that is kana comes from the kana font of the same weight (no kerning across the two). Everything drawn at run time with our font (the stats board, score panel, name tags) takes kana through this.
- `glyph_sheet`: the menus' baked letter sheet is unchanged. While `names::kana()` holds, the sheet gets a kana block under it, baked as `letters-kana-k4.bin` and `-k2.bin`, with its own levels, read in under each of the sheet's levels. `glyphs()` gives the letters with the kana. Plain kana rows come first, and the outlined ones sit at the sheet's own outline offset under them, so the menus' outlined words need no change.
- `main_menu/setup.rs` and `pause.rs` load the disc's names (one line each) before taking the sheet.
- Tests: `kana_have_their_own_cells_under_the_sheet`, `the_kana_sheet_holds_the_sheet_and_the_kana`, `katakana_words_have_outlines`. `baked_sheets_are_current` covers the kana block too (`HST_BAKE_LETTERS=1` rebakes it).

## Result

- After the fix, the same test passes.
- The same shot reads カイト on the card. Shot: `context/b1180/after-jp-crop.png`.
- A match on the Japanese disc, paused (`--stage 1 --play`, `HST_KEYS` Escape), shows キャロル, ジュン, ユウキ, カイト on the score panel and the stats board. Shot: `context/b1180/after-pause-small.png`.

## Memory

- US and European discs: nothing changes.
- Japanese disc, phones (half scale): the sheet grows from 2048×1152 to 2048×2112 px. That is about 4.7 → 8.7 MB at level 0, and about 6.3 → 11.5 MB with its levels (+5.2 MB).
- Japanese disc, desktop (full scale): about 25 → 46 MB with levels.
- The kana block has a blank band (96 of its 480 units tall, about 1 MB on phones). The outlined kana sit at the sheet's own outline offset, so the band is there. A separate small texture or a per-block offset would save it, but that needs the menus' outlined-word drawing (`main_menu.rs`, shared by many tasks) to know two offsets. Not worth it for about 1 MB on one disc only.
- The build grows by about 0.86 MB on every disc (kana sheets 825 KB, fonts 36 KB).

## Review

The spec review found nothing missing. It flagged the blank band (kept, for the reasons above) and the install size (inherent to baking, B646b).

## Not verified / not 1:1

- The menus are ours (PLAN: the front-end needn't match the original). The kana are our font's, not the disc's lettering, and were compared by eye only.
- Kana sit a little taller than Latin capitals (the font's own proportions). Not adjusted.
- Phone memory figures are computed from the sheet sizes, not measured on a device.
- A mod character named in katakana shows it in the menus only while the Japanese disc is in. The stats board draws it on any disc.

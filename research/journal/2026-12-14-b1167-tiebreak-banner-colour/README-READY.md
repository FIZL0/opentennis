# B1167: Tie break banner shows pink with a heavy white rim

## Report

The person's screenshot `context/notes/uploads/20261214-195133-image.png` (134×58 px, taken with Omasnap on the desktop) shows "Tie break" in pink with a heavy white rim. They asked why it isn't the dark glossy red of the disc's and the HD pack's banner.

## Reproduction on main

Main is at b12c27c8 (task/B1167 points there). Release build, `HST_TIEBREAK=1 HST_WEATHER_SEED=1234 tools/shot.sh … --stage 1 --play --pads -,-,-,-`, timed shots through `HST_KEYS`. Captures are in `context/b1167/`.

Average colour of the banner's red pixels:

| Copy | Size | Average colour (RGB) |
|---|---|---|
| Original game (PCSX2 copy 1, slot 5 poked to 6-6, `research/popup_shots2.py`), settled frame `context/b1167/orig/settled.png` | – | (171, 76, 76) |
| Ours, HD pack (`HST_DATA=~/.local/share/hst`, user's mods and settings, hst_hd 1.8) | 1280×720 | (176, 76, 73) |
| Ours, HD pack | 480×270 | (179, 79, 77) |
| Ours, HD pack, through the cut-away and its dissolve | 960×540 | constant every 0.2 s |
| Ours, disc pictures (`HST_BG=1`) | – | (172, 77, 77) |
| Person's picture | 110 px wide | (181, 70, 94) |

- Box-downsampling the pack picture to the reported size (110 px wide) stays red, (167, 78, 76), so this is not mip blending at a small size.
- Result: main does not show the bug at any window size, with or without the pack.

## Cause

The person's lettering is a rounded sans. That is our old M PLUS Rounded stamp.

- Before F102 (commit 25c376ea, 2026-12-07, first released in 2.3.0), `menu_art.rs` stamped "Tie break" over `inpane_tiebreak02` with the RED_UP look: a gradient from (255,170,170) to (195,40,55) with a light rim. That matches the reported colour and shape.
- F102 dropped that stamp, so main shows the disc's picture or the pack's.
- So the person was looking at a copy built before 2026-12-07.
- The portable install `~/Games/opentennis-linux-x86_64` (binary dated 2026-12-10) has no game log from the time of the report, and it ignores `HST_TIEBREAK`, so I could not confirm which copy it was.

## Other pop-ups

Deuce, Match Point and Set Point went to the disc's pictures in the same F102 change (`pop_ups_are_the_discs` test).

The tint path was checked: `popups.rs` maps vertex colour 128 and alpha 128 to 1.0, and INPANE sheets keep their authored alpha (`decode_alpha8`). The measured colours above match the original, so neither the colour nor the alpha path is off.

## Code change

None.

## Comparison picture

`context/notes/asks/B1167/compare.png`

## Next

The person checks that their copy is 2.3.0 or later (2.5.1 is current), then looks at a tiebreak point again.

## Not verified / not 1:1

- Could not tell which copy the person ran: no log from it at that time. The portable build could not be played to a tiebreak, because it ignores the tiebreak start switch.
- Deuce and Match/Set Point were not captured by eye this run. They rely on F102's test and the same draw path.

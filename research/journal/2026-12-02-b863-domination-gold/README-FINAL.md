# B863: DOMINATION ceremony row goes gold

## Problem

The ceremony row DOMINATION (`crates/hst-play/src/play/match_stats/banner_art.rs`, `ROWS[0]`) read as a dull
yellow-green. The user said it "looks like piss". Its old fill stops ran grey-cream at the top into greenish yellow
(220,196,19 / 195,173,20 / 155,138,21 / 148,132,49) with a neutral grey outline (30,30,30).

## Change

The fill is now seven stops of warm metallic gold, top to foot: cream highlight 255,244,206; bright gold 255,218,104;
gold 246,184,44; amber 226,146,26; deep amber 184,104,18; deep bronze band 132,70,14; lighter bronze foot 186,118,38.
The outline is warm dark brown 58,30,8. The white ring is unchanged.

A new test, `domination_is_warm_gold`, checks that every stop keeps red >= green > blue (no yellow-green), that the
top is much lighter than the bronze band, and that the outline is warm.

## Check

I rendered every banner with `HST_BANNER_ART=DIR tools/check.sh -p hst-play save_pngs`, before and after. The
side-by-side (old row, new row, then Game, Set, Match! below for the gold) is at
`context/b863/domination-old-new-gsm.png`. That file is git-ignored and is not in this journal.

The new row sits beside the Game, Set, Match! gold: the same cream-to-gold top, and it goes to bronze low down where
GSM goes to orange.

Compared with the disc's `result_gameset05` picture, the disc's DOMINATION is lemon yellow at the top, going to dark
gold, with an olive-brown outline. Ours is warmer and more metallic on purpose, as the task asked. Front-end
presentation only has to look right.

## Not verified / not 1:1

- There is no in-game `--shot` of the ceremony with DOMINATION showing. The row only shows for a winner rating of 80
  or more, and a short `HST_STATS` shot can't be steered to that. The `save_pngs` render is the same picture the
  ceremony draws when our crisp rows are on.
- The colours are a deliberate design change, not the disc's palette. The disc's reads lemon and olive, which is what
  the user disliked.

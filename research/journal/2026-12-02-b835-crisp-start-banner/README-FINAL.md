# B835 Match intro: crisp "Start the Match!" banner

## What
The words "Start the Match!" are not on the inpane_start sheets (those hold the
pill, the Sets/Games words, the digits and "Set 1"). They are the picture of the
intro's 3D banner model (a 256x64 texture, one picture). The model now wears our
own picture, drawn at screen resolution in Lilita One with the end screen's
"Game, Set, Match!" design (same fill gradient, dark-brown 2 px outline, white
2 px ring; `banner_art.rs` `START_THE_MATCH`, reusing `GAME_SET_MATCH`'s look).

Word boxes were measured off the disc picture with the same method as the end
banner (outer columns/rows of the dark outline), in disc pixels: "Start" x 2-84,
"the" x 92-142, "Match!" x 151-253; capitals' top y 17, baseline y 52.

## How
- `banner_art::StartWords` resource: the model's materials draw our picture, and
  keep the disc texture and the texture-pack key they had.
- `banner_art::dress_start` system: redraws when the window scale changes and
  swaps the materials' texture.
- `--original` or a texture pack that replaces the picture keeps the disc's or
  the pack's picture.
- `intro.rs` builds `StartWords` at the intro's start and removes it at the end.
- `match_stats.rs`: `mod banner_art` made `pub(super)` so `intro` can reach it.

Untouched: the model's alpha/morph animation, the pill, "N Sets N Games",
"Set 1", timing, banner_alpha fade, and sound. Nothing touches the sim.

## Tests
`banner_art` tests (words fill their boxes, letter height) now cover
`START_THE_MATCH`. `tools/check.sh -p hst-play banner_art` and `intro` pass.

## Checked
`HST_INTRO=1 tools/shot.sh ... --play --court 4`, scripted Enter skip, shots at
0.6 s and 0.9 s into the banner, 1280x720 and 960x720, ours vs `--original`
(screenshots in `context/B835/`). A 4x PNG of ours sits beside the disc picture
and beside our "Game, Set, Match!". Letters match the end banner in font, fill
and outline; the layout fits the disc's boxes at both aspects.

## Not verified / not 1:1
- Colours are the end banner's, not the disc picture's (the disc's is a duller
  orange-brown). The task asked for the end screen's look.
- Not compared in-game against an end-screen shot: compared as drawn images
  (same draw code and design values), since the end screen needs a full match.
- Mid-animation, the model's layered fly-in copies blur the words, as the
  disc's do. That is unchanged model animation.

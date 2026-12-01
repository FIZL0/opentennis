# B800 Random card: a computer player's difficulty, not a costume number

## What changed

On the character select, a computer player (COM) on the Random card used to step "Costume ?/1/2/…" with L1/R1 (F6).
That pill is now a difficulty picker: "Random" (default), then each rank that some open character plays at, lowest first.

- Open characters are disc characters × costumes, plus this machine's mod characters by their own AI row.
  Costume packs and joke mods are excluded, as in the draw.
- Ranks are named with the RANK_NAMES short form ("Lv 5" … "Superstar"), in this match's singles/doubles.
- Taps on the pill halves step it too.
- The card's rank line ("COM - Lv 3") shows the picked rank, also on the readied compact card.
  On Random the line stays the device line as before.
- The full card without pills and the Controllers screen card say "Hand ? - Lv 3" (or "Random").
- Readying draws a random (character, costume) among the open ones at that rank (Menu::draw filtered by rank_of),
  like the Gauntlet ladder's rungs. Random still draws anything.

Code: Player.random_rank (was random_costume); Menu::rank_of, com_rank_choices, random_rank, random_rank_name,
step_random_rank in menu_impl.rs; gauntlet::com_ranks (the shared rank table); pills.rs; card.rs; assign.rs;
setup.rs (coms-random shot: 2P readied on the 2nd lowest rank, 3P picking on the 3rd).

## Verified

- Test main_menu::tests::com_picks::a_com_on_random_keeps_its_picked_rank: each rank gets 200 draws, all at that rank;
  mod chars appear at their own rank; Random draws over 3 ranks; a person on Random picks nothing.
- `tools/check.sh -p hst main_menu`: 429 passed.
- Shot: `HST_MENU=coms-random tools/shot.sh context/b800/coms-random2.png` shows "COM - Lv 3" on 3P's header and
  pill "Lv 3"; 2P's card shows "Hand ? - Lv 4" and "COM - Lv 4".

## Not verified / not 1:1

- The Random-card difficulty picker is our front-end design; menus needn't match the original.
- No PINE check needed: the rank only selects which character/costume is drawn; the match then plays that pick unchanged.
- The ranks offered are the ones some open pick plays at, so a rank where every pick is taken by other players is left out.

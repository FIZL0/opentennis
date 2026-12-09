# F105a Handicap as stat grades: match side

Match side of the per-player handicap from concept K23. A handicap is no longer a run-speed cut: each player picks
stat grades (F to S) for the categories the handicap changes, and a lowered Footwork still wears the leg weights. The
UI sheet that sets grades is F105b, not done here.

## What's in
- **`hst_base::grades`**: `Handicap` holds one `Grade` per category: `Own` (the character's own grade), `At(grade)`,
  or `Down(n)`, plus `assist`. `LETTERS` names the grades. `graded_some` grades only the categories the handicap
  sets; when every category is `None` the row is left untouched. `Handicap::grades(own)` returns `None` where a
  result equals the character's own grade, so own grades leave the row bit-for-bit as it was (replays stay exact).
  `weights(own)`: none unless Footwork is lowered; one or two grades down gives one weight, three or more gives two.
- **The `--handicap` word**: one word per match slot, comma separated. `0`, `1` or `2` are the old weight levels.
  Otherwise five characters, one per category: `-` own, a letter F E D C B A S, or a digit 1 to 6 for that many
  grades down. A trailing `+` turns on the sweet-spot assist, so `-----+` is assist only. The old `1` now means
  Footwork one grade down (one weight) and the old `2` means Footwork three grades down (two weights), so a player
  wears as many weights as before. Grades never drop below F, so an F mover given `1` plays as is, with no weight.
  The word is what saves and lobby JSON store; old saves' numbers still read as the old weights.
- **`hst-sim`**: `Body.handicap` is a small struct, `{weights, assist}`. It no longer touches the run:
  `Body::size()` is always 100 and `handicap_size` is gone. The B40g1 sim test is replaced by
  `k23_handicap_weights_leave_the_run`, which shows weights and assist leave the run bit-identical.
- **`hst-play` `handicap.rs`**: `apply` at setup sets the weights and assist on the body. A PostStartup system,
  `grade`, runs after setup and after the offbeat rules' start, and grades each handicapped player through
  `offbeat/stats.rs` `regrade`. `regrade` feeds the row the same way Everyone's stats does; the shared code is now
  `feed`. With Everyone's stats on, the categories the handicap leaves alone take the rule's grade, a category set to
  the character's own grade puts their own back (`Handicap::chosen`), and the rule's run pace (fast and slow players)
  is applied again.
- **Assist**: `offbeat::sweet` now takes the player, and `all_sweet(g, i)` is the Sweet spot rule or that player's
  assist. The dive and stroke errors in `timing.rs` use `all_sweet`.
- **Online**: `Pick` gains `grades`. Only the host sets it, and it stays on the seat like `handicap` does, through
  peer repicks, computer repicks and vanilla. A new `Cmd::Grades(seat, Handicap)` and `Room::set_grades` lock while a
  match is resuming, as `Cmd::Handicap` does. `netplay::flags` writes `Handicaps::seats`: a seat's grades where set,
  otherwise its old weights. A seat with only old weights set gives the unchanged old flag.
- **Rematch**: the menu relaunches with the same flags, and online the room keeps the seats' picks, so the handicap
  carries over. The local menu still holds only the old 0/1/2 levels and nothing sends `Cmd::Grades` yet: storing and
  sending grades from the menus is F105b's sheet.
- **Mod characters**: their own grades are read from their row with `grades_of` as the select card does: shots take
  their power from whoever they hit, plus what the mod's own tables fly faster (`power_gain`).
- **Menu text**: the pill on the Ready to play? screen reads "Footwork N down" for now. It is temporary until F105b's
  sheet lands.

## Verification
- `hst-base` grades: `handicap_grades_some_categories`, `handicap_words_and_weights`. Pass.
- `net/tests`: `handicap_grades_are_the_hosts_and_stay_on_their_seats`. Pass.
- `hst-play`: `handicap_flag_reads_words_and_old_weights`, and `handicap_grades_a_player_like_the_stock_row` on the
  disc. A Serve F and Footwork A player matches the `graded_some` stats, power and aim. A player with no handicap, and
  one at its own grades, plays identically to an unhandicapped match. Old `2` gives Footwork three grades down and two
  weights. Pass.
- Netplay `flags_carry_the_handicap_grades`. Pass.
- `hst-sim` `k23_handicap_weights_leave_the_run`. Pass.
- `hst` main menu handicap test now checks weights `[1,2]`. Pass.

## Not verified / not 1:1
- The handicap is our own addition (K23), not in the original, so there is nothing to check against the real game.
  With no handicap the match is unchanged: own grades leave every row untouched, and a test covers it.
- The original's handicap weights slowed the run to 80% and 70%. That is gone by the user's choice in K23: Footwork
  grades replace it. The weights stay as a look only.
- A mod character's own grades come from the same reading of its row as its select card, but a mod downloaded in a
  lobby without the disc's rows falls back to its §6 grades on the card; the match always reads the row.
- Not checked in a live match or by screenshot. There is no UI to set grades yet (F105b).

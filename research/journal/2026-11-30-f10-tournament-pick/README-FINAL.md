# F10 Tournament: players pick their character before each match

Task F10 (Tournament, local). Players pick their character when it is their turn to play. F8 drew a random
character per entrant at the draw, with no character select.

## What changed

- **Play opens the select.** From the Standings, Play (or the count running out) on a match with a person in it
  opens the usual character select (Chars screen, then the Confirm strip) for that match's two entrants. Singles only.
- **Seats.** A person's seat is held open: any controller's ✕ or Enter takes it. Their name is on the card, and on
  the open card under "to join" while it waits.
- **Computer entrants.** Their card is already ready on a random character and costume. A joining controller cannot
  take it or re-pick it.
- **Locked for a cup.** No Singles/Doubles swap and no name picker. Court, sets and games belong to the cup and refuse
  changes. Umpire, markers and handicap still work.
- **Start and back.** Start begins the match with the cup's rules and the entrants' names. ○ with nobody seated goes
  back to the Standings and the match stays next.
- **Next match.** A person's card starts on the Random card, as on the usual select.
- **Watch and Skip.** Watch (computer vs computer shown) and Skip (played out unseen) use random picks for both sides.
- **Cup state.** The cup no longer stores drawn picks. It keeps each entrant's last played character and costume, for
  the Standings' next-match faces and the champion's face. A face is left out until that entrant has played.
- **Old saves.** Saves made before F10 still load. Their drawn picks are dropped and nobody counts as played.
- **Draw unchanged.** Lines and byes are the same for a given seed.
- **Online cups (F9).** The host's line-up starts each side on a random pick instead of the drawn one. A person still
  picks on their own machine, as in F9.
- **Shot.** New HST_MENU shot `tour-pick`: the select for the sample Standings' next match (Dad on the keyboard,
  Grandpa's seat open). Taken to `context/f10/tour-pick3.png`, not committed.
- **Tests.** Tournament tests (old-save load, random picks never clash) and tour tests (pick flow end to end, back
  off the select, watched match starts at once). All passing.

## Not verified / not 1:1

- The front-end does not have to match the original (PLAN.md), so there is no comparison to the original. The
  person's mockup (a claude.ai artifact) could not be opened from the unattended run. The layout follows the existing
  select, not the mockup.
- One person entered under two names, with only one controller, cannot fill both seats on the select. They go back
  and use the Standings' "Not here?" pop-up (Plays, Watch, Skip). Before this, the second seat silently became the
  computer's.
- The select still shows the Singles/Doubles pill and the Name key in its legend, though both do nothing during a
  cup's pick.
- Online, two typed names playing on the host's own machine meet on random picks (F9 had them on drawn picks). Online
  cups record each side's pick at the launch, for the faces.
- Not played through by hand in the running game. Checked by unit tests and the HST_MENU shot.

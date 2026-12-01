# F34: online Team up (concept K5, option A)

Lobby players play doubles together against the computer, sharing one run of Gauntlet or Challenge.

## What landed

- **Online menu**: a fifth coloured bar, *Team up* (between Tournament and Find a lobby), opens a small menu: Gauntlet,
  Challenge, Cancel. Picking a mode hosts a doubles lobby already set to it.
- **Lobby mode pill**: Singles → Doubles → Tournament → Singles is unchanged. On a team-up lobby, the host's pill (□,
  Tab, a tap, or Tab on the online character select) opens the Team up menu again: Gauntlet, Challenge, Singles (leaves
  team-up), Cancel. Everyone stays in the lobby. The gold pill reads "Gauntlet" or "Challenge" instead of "Tournament".
- **Room state**: `Room::team` (0 off, Gauntlet, Challenge) and `Room::run` (the host's run, as JSON text) are synced to
  guests by `Cmd::TeamUp` / `Cmd::TeamRun`. Team-up turns Tournament off and doubles on; Doubles or Tour(true) turns
  team-up off. Starting a team match is lockstep and clears `ready`, as a cup match does; settle never auto-starts it.
- **Host's Start** opens the mode's own pages for the team: Gauntlet's Setup (or the run under way), or Challenge's list.
- **Each match is a line-up** (the online cup's `Cmd::Lineup`): the host and the first guest sit on side one with their
  lobby picks, the run's two computer players on the other side; a third person watches. The host waits for everyone to
  come back from the last match (`cup_waiting`), then sends venue, line-up and run, and starts once the room has them.
  The run text ends the lobby's own picking; people keep their lobby characters.
- **Gauntlet**: the team ladder uses the computer players' doubles ranks. Each rung draws a pair (two characters of that
  rank, avoiding yours where it can; the first is drawn as in a solo run). A finished run is a *team best*
  (`Saved::team`), saved on every machine in it; the solo run and best are never touched. Guests see the host's pages
  (Ladder shows "YOUR TEAM AGAINST" with both computer cards) and only watch; ○ asks to leave.
- **Challenge**: the host's progress picks the match, and only doubles matches are offered (singles greyed out, "Play it
  on your own"). The host's save takes the result as a solo match's would. A guest's save takes a win only on a match
  already open there; nothing else counts (the result page says so). Guests' result page has one row, Lobby.
- **Someone leaves**: the computer plays their seat (keeping its pick from match to match) and the run goes on. If the
  host leaves, the lobby closes, which ends the run.
- Tournament (`online/cup.rs`) is untouched. No Gauntlet versus race (daily challenge mode is queued separately).

## Tests

`online::team::tests` (menu, line-up/start, partner left/waiting, guest follows Gauntlet, team best apart, Challenge
wire), `gauntlet::tests::team_run_draws_a_pair`, `challenge_screen::tests::challenge_screen_team_up`,
`hst_base::net` `team_up_lobby_and_run`. Online menu tests moved to the new row numbers.

## Not verified / not 1:1

- Not played over a real network: flows are covered by unit tests only (no two-machine run, no `--shot` of the new bar
  or menu). The Online menu now fits five big bars in the space four had; the short-view squeeze is the existing one.
- Challenge grade limits (beginners only etc.) are not enforced on online lobby picks; the host's pick rules don't
  reach guests' characters.
- Guests' Challenge losses never count on their saves (only the host's progress takes losses).
- Joining mid-run is not refused, but once a line-up fills all four seats a join is turned away ("not enough open
  seats") until the lobby's next change.
- The Gauntlet ladder page shows only the computer pair's cards, not your team's.
- A guest following a Challenge run stays in the lobby between matches (it sees only the host's line-up), and its
  result page follows its own save.
- Team up is a concept-A design of ours (front-end): nothing here is from the original game.
- Review follow-ups (not done here): an ordinary lobby can't switch into team-up (only the Online menu's Team up bar
  enters it, since the Tournament cycle was left alone), filed as its own task; Cancel on the Team up menu opened from
  the online character select leaves the host in the lobby; only one player per machine joins the team (a second local
  controller watches); a Gauntlet guest drops any pending match result each frame (its result is the host's).
- Fixed after review: the host's teammate is the guest seated first (not peer-id order); picking the lobby's current
  mode again keeps the run under way.

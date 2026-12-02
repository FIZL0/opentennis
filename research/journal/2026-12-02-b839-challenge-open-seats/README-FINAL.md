# B839 Challenge opened to online: seats 3 and 4 are the match's computer players

## What
A Challenge lobby opened to online (△ on Challenge's match list) now shows
seats 3P and 4P filled with the chosen match's computer players. A singles
match's one computer player sits in both seats, as the team match plays it.
Only seat 2P stays open, so one buddy can join. Same as the Gauntlet lobby
(B838).

## How
- `open_foes` (`crates/hst/src/play/main_menu/online/open.rs`) now covers
  Challenge too, through `open_challenge_foes`. It uses the match selected on
  the list when the lobby was opened (`challenge.at`), with its setup built
  from the host's progress. A doubles match seats its two computer players.
  A singles match seats its one computer player twice, the second in its next
  costume (`as_doubles`). A costume the match leaves open avoids the looks of
  the people in 1P/2P.
- New shared `challenge_foes`, also used by the team match's `team_foes` in
  `team.rs`, so the lobby and the match pick the same two.
- `held_mode` names the modes whose opened lobby holds 3P/4P (Gauntlet and
  Challenge).
- So the B838 locks now apply to Challenge too: a guest's Swap team never
  lands on 3P/4P, the host's edits there are turned away, and a person carried
  there goes back to 2P. The Start line reads "· 1 seat open" while waiting
  and "· Lobby full" once the buddy is in.
- New `HST_MENU=lobby-challenge` sample (class 1's first singles match), mapped
  in `setup.rs`.

## Tests
`open_tests` `challenge_lobby_seats_the_match`: a singles match seats the one
computer player in 3P and 4P in two costumes, equal to what the team match's
picks give; only 2P is open; a buddy fills it, leaving no open seat and
"Lobby full"; a guest's swap is refused; a host's press on 4P is refused; a
doubles match seats its two computer players.
`tools/check.sh -p hst open_tests` passes.

## Checked
Shot at `context/b839/lobby.png` (not in git): 1P Kaito, 2P Sunny Day (Cody),
3P Ashley costume 6 and 4P Ashley costume 7 as Computer, Start reads
"4 of 4 ready · Lobby full".

## Not verified / not 1:1
- Front-end and online lobby only. The original has no online, so there is
  nothing to verify against the game.
- The second-joiner refusal is covered by the room having no open seat (the
  relay's existing "not enough open seats" rule). It was not run end to end
  over a real network.
- The seats show the match chosen when the lobby was opened. After Start, the
  host can pick another match on the list, and the team match then seats that
  one's computer players.
- A costume the match leaves open is chosen against the lobby's 1P/2P looks.
  If a person changes look, the seats are re-sent.
- The host's legend still shows its usual hints on 3P/4P, though those presses
  are turned away (as in B838).

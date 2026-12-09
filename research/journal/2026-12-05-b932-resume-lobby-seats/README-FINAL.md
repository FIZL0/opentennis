# B932: resumed lobby opens on the save's players

Resuming a saved match from an online lobby (Continue, then Resume) had three problems: 1P's card said
"Press to join" but 1P could not rejoin, the saved players could not be changed, and the computer seats
showed Random `?` cards with "Hand ?".

Wanted: the seats open on the save's players; this machine's pad rejoins 1P with ✕; any seat may change
character, costume or hand, or swap human and CPU, before Resume. Score, court, umpire and rules stay the save's.

## 1. Reproduction (before)

The exact user save is not on this machine. The neighbouring cases below reproduce every symptom.
Source: `context/b932/before.log` (a test driving a real lobby host thread) and
`context/b932/before-hst-play.log` (game side).

- (a) Save whose 1P was this machine ("host"): the room's seats were right, but the menu showed 1P on
  Random and the computers as `?`. Their picks still carried the Random flag. The pad's join and a change
  to 2P were dropped, because every seat edit was locked while resuming.
- (b) Save whose 1P was a guest who is not here (the host only watched): the host's own seated player made
  the resume refuse ("someone here wasn't in it"). When the host had no seat, the save's seats replaced the
  room and this machine held none. Its ✕ was either locked, or (unlocked) it added a computer. A pick from a
  seatless peer was rejected by the room.
- Game side: resuming with a changed 2P loaded the whole saved state, so 2P kept the old character's data
  (chars `[6,2,1,3]` where `[6,2,9,3]` was wanted).

## 2. Fix

- `hst-base` `net.rs`:
  - `Resume::drawn` clears the Random flag on the saved seats when the host offers it, so cards show the
    drawn characters.
  - `resume_on` no longer refuses because of the host's own players.
  - A seatless peer's single pick while resuming takes the seat the save keeps open (else the first open
    one), on that seat's saved pick (`Room::rejoin_saved`).
  - `waiting()` counts only saved people's seats that are still empty and whose player is not seated
    elsewhere. A seat given to the pad or to the computer therefore stops blocking Start.
  - Start no longer forces the save's seats back over the lobby's.
- `hst-base` `thread.rs`: picks, computer seats, hand swaps and handicaps are allowed while resuming, and so
  are guests' repick and team. Venue, court and umpire mods, random court, doubles, vanilla, marks and team
  stay locked.
- `hst` menu, `online/resume.rs` (new):
  - This machine's seats take the room's saved pick once while resuming (`take_saved_picks`), so 1P's card
    shows the saved character and later picks keep it.
  - ✕ on an open seat, while this machine has no seat, sends its pick back. The help label reads "Join"
    (`can_rejoin` / `rejoin`).
  - `resume_locked` keeps only settings and mode locked.
- `hst-play` `play/score_carry.rs` (new):
  - If the players are the save's (characters, costumes, hands, handicaps, mods), the saved state loads
    exactly as before.
  - Otherwise only the save's score is carried onto a fresh match with the new line-up, and the point in
    progress is replayed as a let. The saved state holds each player's character data, so it cannot be
    loaded as is.

## 3. After (tests)

- `hst` `online/resume_tests.rs`: `a_saved_doubles_match_opens_on_its_players_and_takes_a_changed_one`,
  `the_pad_takes_back_1p_with_x`.
- `hst-base` `net/tests.rs`: `a_resumed_lobby_lets_the_host_take_a_saved_seat_and_change_it`.
- `hst-play` netplay test `a_resumed_match_takes_a_changed_character_at_the_saved_score`: two machines,
  save at 3-2, 30-15, 2P changed. Both start at the saved score with the new character's data and stay in
  step. This test fails on the old code.
- Existing `a_saved_match_is_resumed_or_not` no longer expects seat edits to be refused.
- Full runs passed: `hst` 741, `hst-base` 360, `hst-play` 344 plus netplay 49. Log: `context/b932/after.log`.

## 4. Not verified / not 1:1

- Not tried live with two real machines or the user's own save. Only the tests above.
- A changed line-up loses the point in progress (replayed as a let), the save's match stats, the RNG and the
  player positions. Only the score carries over.
- With two seats waiting for absent players, ✕ fills the first kept seat, not necessarily the card pressed.
- Two local players of this machine in the save versus one local player now: not handled specially.
- The CPU tier is its costume, as before. A computer seat given to a person keeps the saved pick.

## Review

A spec review of the diff found, and this commit fixed:
- A seatless guest could take a seat kept for an absent saved player. Now only the host's own pad can (a guest comes back by its player id).
- ✕ on any open card seated you in the first kept seat. Now ✕ is offered only on the seat the room gives you.
- Seat swaps, handicaps and guests' team switches had been unlocked. They stay the save's again.
- A seat left and taken again during the same resume now gets the saved pick again.

Left as it is (noted, not fixed):
- A saved guest who comes back after their seat was given to the pad or to the computer is turned away (no open seat).

# F90: cup match player select uses the normal roster

## Task

Tournament (cup) per-match player select should work like a normal match's roster:
focus and move work, each card is named after its entrant, a computer entrant's
character can be picked (not only random), and an entrant can be switched between
computer and a real player between cup matches.

## What changed

- New `crates/hst/src/play/main_menu/tour_roster.rs`: on a cup's select, whoever is
  seated drives it (1P's device if seated on any card, else the first seated device).
  Hooked at the top of `Menu::lead()` in `menu_impl.rs`.
- `card_carry.rs`: carrying cards is allowed on a cup's select too. The "1P's seat
  never left without a controller" rule is off there: cards keep their entrants,
  the players move. Up onto the cards also works when a card can be switched.
- 1P's ✕ on a card: a seat open for a person becomes the computer's for this match
  (Random card, pick opens for 1P). On a computer's card it opens for a person again.
  A team of people's second seat in doubles is not switchable (its teammate picks).
- A device's ✕ with no person's seat open takes a computer player's seat (it plays
  that entrant this match).
- Computer cards (singles and computer doubles teams) start not ready on their random
  pick. A ready person drives them with the COM cursor; ✕ keeps the pick. In doubles
  only another team of people's second seat is held from the other team.
- Computer entrants' cards read "Computer" while the computer plays them, the person's
  own (device) name when a person takes them. People's cards always show their names.
- The two-computer-players pop-up always offers "Play it" first (`tour_screen.rs`),
  opening the select so someone can take a seat.
- Who plays an entrant is per match, not saved in the cup: each match's select starts
  from the entrants as entered.

## Tests

- New `crates/hst/src/play/main_menu/tests/tour_roster.rs` (4 tests): cup match opens
  the roster with entrant names and the card moves; a computer's card takes a pick; an
  entrant switches computer↔person and a two-computer match can be played by a pad
  joining; the computer plays an entrant in one match and a person's seat is open for
  them again in the next.
- Updated `tour.rs` test `a_match_starts_after_its_person_picks` for the not-ready
  computer card.
- `tools/check.sh -p hst`: all passed.

## Not verified / not 1:1

- Front-end only. The original game has no such screen (menus are ours per PLAN.md),
  so there is no PINE comparison.
- Not checked by eye on screen (no screenshot run). The open card shows no hint that
  ✕ hands it to the computer.
- With Computer matches set to Watch or Skip, a two-computer match still never opens
  the select (only Ask's "Play it" does).
- The switch is not stored in the cup, by design.
- Starting a match with a computer in it now takes one more ✕ (the computer's pick).

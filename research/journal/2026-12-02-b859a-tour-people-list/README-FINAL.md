# B859a: tournament "Who's playing?" people list

The setup screen was a long grey list of numbered lines, most of them "Computer Team". It is now a people list
with a summary panel beside it.

## What changed

- Left: one line per person (singles and doubles alike), no computer lines. "+ Add name" opens the keyboard
  (on-screen keys on pad and touch). A "Recent names" heading lists saved names to pick with Enter. Each person
  line has an x to tap (one tap removes); □ and Delete also remove. In doubles, removing a person closes the list up.
- Right (wide views): a big "6 players" line with the rest of the count under it ("3 teams · 8-team cup ·
  5 computer teams" in doubles; "6 players · 16-player cup · 10 computer" in singles). Then the rows Matches
  (Singles/Doubles; the list is kept when switching), Cup size (was Draw Size), Courts, Final On, Sets, Games,
  Computer Matches, and the Draw button.
- Narrow (portrait) views: one scrolled list, with the count as its foot line.
- Draw shows "The draw" first, offline only; online cups still start at once. It lists the teams (a person left
  alone shows "+ a computer partner") and the first-round matches in a box sized to its lines, with Start,
  Re-draw and Change players buttons. △ re-draws, ○ goes back to the list unchanged. Nothing is saved until Start.
- The B856 two-names-per-team typing is removed: one name per person.

Code: `crates/hst/src/play/main_menu/tour_screen.rs` (setup layout, count line, drawn screen, cards),
`tour.rs` (preview, preview step, start, drawn cup, people-list lines and editing),
`play/tournament.rs` (people names, set people, rename and remove person, toggle doubles).
New menu samples: tour-empty, tour-six, tour-drawn, tour-doubles-six, tour-doubles-drawn.

## Tests

- `tests/tour_setup.rs`: `the_people_list_adds_and_removes`, `the_drawn_cup_redraws_and_starts`.
- Older doubles tests updated for one name per person and the Start step.

## Screenshots (checked by eye, in `context/b859a/`, git-ignored)

Empty list, six-name doubles list, and the drawn result for singles and doubles, at 16:9 (1280x720), 4:3
(960x720) and portrait 540x960. All lay out; scaling is uniform.

## Not verified / not 1:1

- The front-end is ours to design (PLAN.md), so there is no comparison with the original.
- The "·" separator is drawn as a small dot by the menus' dotted-text helper, because the font has no "·" glyph.
- The read-only row the online guest sees still says "Draw Size".
- The random pairing of people into teams is B859, landing next on the same branch.
- Online cups (singles only) skip The draw and start at once as before: a re-draw there would need the lobby to
  resync the cup; not asked for the online lobby.
- The draw shows the first round's matches (who plays whom), not the full bracket tree; the bracket follows on the
  Standings after Start.

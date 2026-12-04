# F75 — Drop-in players in local matches

Task: a free controller can take a computer player's seat during a local match, and a player can hand their seat back.

## What

- **Pause menu, controller screen** (`crates/hst/src/play/main_menu/drop_in.rs`, hooks in `menu_assign_step.rs`,
  `pause.rs`, `legend.rs`):
  - a free controller's ✕ takes a computer seat;
  - a seated non-1P person's ○ hands it back to the computer;
  - 1P's △ on a seat toggles it (opens a computer seat, or gives a person's seat to the computer).
  - Done hands a `Seating` to `hst_play::play::drop_in::DropIn`, which applies it at the end of the next point's
    set-up tick (`instant.set_up`, never during instant replays): `Pads.seats`, `PadSlots`, `g.humans`.
- **Match-end screen** (`match_stats/next.rs`, `drop_in_press`): a free controller's Start joins the next match, a
  seated one's Start leaves it. A note shows for 3 s.
- **Back to the front-end:** the seats the match ends with go back to the front-end (`take_next`, applied in
  `pause.rs` `seats_back`) for Rematch, New Match and Gauntlet.
- **Which seats are open** (`next::drop_in_open`): none online, none in a Challenge or a Daily challenge; in a
  Gauntlet doubles only the partner seat (2P). `gauntlet/step.rs` drops the partner device if it is handed back.

## Tests

- `hst-play` `drop_in::tests::computer_seat_to_a_person_and_back_at_point_start`: seat 1 becomes human at point
  start, bots off, aim read from the joined pad's stick; then back.
- `hst-play` `next::tests::drop_in_on_the_end_screen`.
- `hst` `main_menu::drop_in::tests::join_and_hand_back_over_the_pause`.
- `hst` `pause::tests::reassign_in_a_match` updated: △ on a computer seat now opens it instead of doing nothing.

With nobody joining, `DropIn` stays empty and nothing is written; the replay tests are unaffected.

## Not verified / not 1:1

- Ours, not the original's. The original fixes sides and humans for the whole match; this is an addition, so no
  oracle or PINE proof applies.
- No live run with real controllers and no screenshot of the pause or end screens (unattended run, unit tests
  only). The legend labels "Open Seat" and "To COM" are unchecked on screen.
- The next point's set-up tick itself runs with the old seats; the new ones play from the tick after. Same as an
  online bot takeover.
- A change asked for during an instant replay waits until the replay ends and a real point set-up happens.
- The end-screen notes are new label textures in the existing style; not compared by eye.
- The match-end screen listens for a controller's Start only: the keyboard can't join or leave there (it can over the pause menu).
- While a drop-in is waiting, a plain controller swap between seats people already hold also waits for the next point (it rides in the same pending seating, which would otherwise overwrite it); with nothing waiting, swaps apply at once as before.
- The hst-play test sets the seat's input slot directly; that a real gamepad's buttons reach the slot is the existing `read_input`/`PadSlots` path, not exercised here.

Review notes: a pending change from a match's last point can't leak into the next match — every match is a fresh mode with fresh resources (`hst-play/src/mode.rs`), and `NEXT` is cleared at its Startup.

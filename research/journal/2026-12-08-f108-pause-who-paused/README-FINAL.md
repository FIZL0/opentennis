# F108 — pause shows who paused, guards the others' buttons

Ours (presentation and menu input only; the match is frozen under the pause, its clock and RNG untouched).

- `crates/hst/src/play/menu/pauser.rs`: `Pauser` (seat + guard ticks), `GUARD` = 30 menu ticks (0.5 s at 60 Hz),
  `of(seat, humans)` (no pauser with fewer than two people), the tag's words and hand tint. Unit tests for the guard.
- `menu.rs` `step`: every press is read per device with its seat (`PadSlots`: a pad by its slot, the keyboard and the
  pointer by `keys()`). The device whose Start opened the pause is the pauser; while its guard runs, any other seat's
  (or a seatless device's) presses, held directions, clicks and taps are dropped. The guard counts down in `Menu::tick`.
- People in the match: local `Pads::slot_of` over the players; online the room's human seats (every machine's).
- Tag: a pill in the menus' seat colour (`main_menu::COLOURS`: 1P pink, 2P orange, 3P blue, 4P green) with
  "P2 paused" (word.tm2, as the dialog's rows) over the dialog, the 3D menu hand tinted toward that colour pointing at
  it. It sits in the dialog's column, so `Place` scales it with the dialog at any aspect ratio.
- Online: `Msg::Pause(open, by)` (same-build peers only, so the wire change is safe). `front_end::PausedBy` is the
  one-shot hand-off: the pause screen leaves its own for `netplay::watch` to send; `netplay` leaves a peer's for
  `set_paused` to take, which opens the menu with that pauser, so this machine's players (never the remote seat) wait
  out the same guard.
- `HST_PAUSE_BY=<1..4>` with `HST_PAUSE` opens the timed pause as that seat, for `--shot`.

Not done: a held direction from another player that is still held when the guard ends counts as a fresh press then
(the menu's own repeat restarts); judged intentional after half a second.

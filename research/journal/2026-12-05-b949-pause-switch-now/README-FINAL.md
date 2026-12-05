# B949: pause menu switch takes effect at once

Pause menu Controllers: switching a player to computer only took effect at the next point. F75's DropIn waited for the
next point set-up, and the pause board and player label still said 4P (or COM) in the meantime. A real player now
takes a computer seat there too.

## Reproduced

- Yes. New test `play::main_menu::pause::tests::a_switch_over_the_pause_plays_from_the_resume` (crates/hst) failed on
  the old code: after Done, the match's Pads seats stayed [true,false,false,false] instead of [true,true,false,false].
  Log: `context/b949/before.log` (scratch, not committed).
- After the fix it passes, with the other pause tests (14 in total).

## Fix

- In `pause.rs`, the assignment's Done, when a seat changes hands, now calls a new `seat_now`. It:
  - sets the match's PadSlots and Pads.seats right away, so `control` reads the new seat on the next tick and every
    label from `Pads::slot_of` (pause board, markers, name tags, panel) shows 1P..4P or COM at once;
  - clears any waiting DropIn change;
  - records the seats for the front-end (`drop_in::set_next`).
- Without a Pads resource it falls back to the old next-point DropIn.
- Joining a computer seat already existed (F75 `drop_in_join`); it now also applies at once.

## Test coverage

- COM to person (label COM to 2P), and person to COM (2P to COM).
- Done with no change leaves the seats and front-end state untouched.
- A test-only lock (FRONT) keeps this test and `swapped_seats_drive_the_front_end_after_the_match` from racing on the
  global front-end seats.
- With no switch nothing runs, so matches play exactly as before.

## Not verified / not 1:1

- Not checked live in PCSX2 or in the running remaster.
- Drop-in is a remaster addition, not in the original, so there is no original behaviour to compare against.
- A seat changing hands mid-point means the computer takes over mid-rally with whatever AI state it has. Not checked
  by eye.

## After review

- The pause test also covers doubles, the case reported: 4P (match player 3) handed to the computer reads "COM" at once.
- New hst-play test `drop_in::tests::a_seat_changes_hands_mid_point`: a person takes the computer's 2P mid-rally, then
  hands it back mid-rally; `control` swaps who drives the player on the next tick, and the computers go on to finish
  three more points (the computer has its own state for every player, reset each point, so a mid-point takeover
  doesn't hang). How well the computer plays out the rest of that point was not checked by eye.

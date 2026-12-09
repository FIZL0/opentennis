# F107: Instant Replays and Replays per Point settings

Settings → Gameplay now has two rows for the instant replay (□) that were not configurable before:
"Instant Replays" and "Replays per Point". The game's own replays and □ can be turned off or capped.

## What

- **Instant Replays** (`instant_replays`): On = the game's own replays plus □; Asked Only = only □;
  Off = no replays, automatic ones included.
- **Replays per Point** (`replays_per_point`): 1, 2, 3 or Unlimited. Default 1. It caps how many times □
  can replay the current point.
- The setting lives in the new module `crates/hst-base/src/replay_choice.rs`. It is saved in
  `settings.txt` as the lines `instant_replays` and `replays_per_point`. The match flags are
  `--replays` and `--replays-per-point`. At the defaults neither is written.
- Match state: `Instant::point_asked` counts the □ replays of the current point. It is snapshotted with
  the rest of the state, so rollback stays consistent. It resets at each new point.
- The cap is checked in `instant_replay`'s `buttons()`. Off is gated there too. The game's own replay
  option still replays match point when the setting is Off, so that path needs its own gate. The
  crowd's cheer reads the replay decision, and that decision is left untouched.

## Online

- The host's Instant Replays goes to the guests in the room (`Room::replays`, default 0, omitted on the
  wire) and through `netplay::flags`.
- □ replays at most once a point online, whatever the setting. Automatic replays still play in
  lockstep as before.

## Placement

The brief said "Settings → Match". There is no Match tab. Gameplay is the tab for match rules, so the
rows went there, after Match Rumble.

## Hint

There was no in-match □ hint before. A "Replay" item was added to the keyboard key hints. It shows
only while □ can still ask for a replay (`askable()`).

## Checks

- `replay_choice` test `defaults_have_no_flags_and_choices_round_trip`.
- `instant_replay` tests `square_replays_a_point_at_most_per_point_times` and `replays_off_and_asked_only`.
  Both were mutation-checked: they fail with the cap removed.
- `netplay` tests `flags_carry_instant_replays` and `online_a_point_replays_once`. Rollback and lockstep
  stay in sync while □ is mashed with Unlimited set, and each point replays once.
- The existing `rollback_at_150ms_stays_in_sync` now expects at least one replay instead of more than
  one, because the online cap gives one per point.
- `options` test `replay_rows`: the dropdowns sit inside the view at aspects 4, 21:9, 16:9, 4:3, 9:16
  and 0.4.
- Key hints test for the new "Replay" item.
- Replay tests in hst-play and hst-sim still pass bit-exact.
- Full `hst` suite: 845 passed. `clubhouse` `profile_name_row_live_clicks` failed once in a full run and
  passed on rerun. It looks flaky and is not related to this change.

## Not verified / not 1:1

- No PCSX2 comparison. These settings are ours, not the original's.
- The touch pad's □ is still hidden in matches (B765). Touch players cannot ask for a replay and get no
  hint. A follow-up was filed for this.
- Pad players have no on-screen □ hint. There never was one.
- A guest whose own setting differs from the host's has no end-to-end test. Only the flags are checked.
- Replays per Point has no effect online, by design.

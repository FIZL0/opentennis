# B1143: a replay plays the last emote voice at its start

User report 2026-12-11: choosing an instant replay sometimes plays the player's last upset emote voice at the start,
every time.

## Cause
- A replay chosen with □ (as with the game's own replay and △) rewinds to the point's serve set-up and runs the
  ticks up to its first shown tick unseen and unheard. `replay_pace` (B1101, B997): a □ replay is first shown 13
  ticks after the toss.
- `replay_pace::hush` cleared the skipped ticks' queued sounds, cheers and umpire words, but not the voice lines
  (`Game::lines`, played by `emote::play_lines`).
- A human who flicked an emote while waiting for that point's serve (often the upset one, after losing the point
  before) made the emote again during the skip, since the replay's pads hold the flick. Its voice line then played
  as the replay started, every time that point was replayed. It is not a stale cue from the snapshot.

## What changed
- `replay_pace::Pace::skipping` is the condition `hush` already used, now shared.
- `emote::play_lines` drops emote and reaction voice lines while a replay skips. It keeps the `Line::Cut`s.
- Lines after the replay's first shown tick (its own emotes and reactions at their moment) play as before.

## Checked
- Reproduced first with the new test `instant_replay/emote_voice_tests.rs`,
  `a_replay_chosen_after_an_emote_plays_no_emote_voice`: 2P human flicks down (the big-loss emote) at tick 10 of
  1P's serve wait; □ is forced as the board's pause runs out; the test counts voice-line plays in a test mixer from
  the replay's start to its rally. On main's code it failed with "the replay's start played 1 voice lines".
- After the fix it passes.
- `tools/check.sh -p hst-play`: instant_replay (36), emote (21) and replay_pace (10) tests pass.

## Not verified / not 1:1
- Emotes are ours (B145, an addition), so there is no original to compare against.
- Not checked live in the running game by ear; the test's mixer count stands in for it.

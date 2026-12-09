# B994 — the point's score call is silent through an instant replay

## What the user saw

The task first read "the score doesn't count the point after a replay". On 2026-12-08 the user clarified that they meant the point's score audio isn't played.

## Scoring: checked, not broken

Real-game runs of the current build (P2 on keyboard vs CPUs, doubles; □ replay, ○ skip, △ restart, a game-winning point) awarded every replayed point once, onto the pre-point score. The serve panel and the score pop-up agreed.

The user's own recording of the bug session, played back with `HST_REPLAY`, never started an instant replay.

Test `a_replayed_point_is_scored_once` locks this in: □ replay, and □ then ○ skip. The award lands on the same tick of the point as without the replay, and the score at the next serve is the same as without it.

## Cause of the silence

The sounds' de-duplication (`heard`: a sound plays only the first time its tick number is heard, so a netplay rollback's re-run doesn't play sounds twice) keeps the tick count in the match snapshot.

The instant replay restores the serve's snapshot, so the tick count went back. The replayed ticks then looked like a rollback re-run:

- every sound in the last ~120 ticks before □ stayed silent (the umpire's line call and score call, the point jingle, cheers);
- the flight whistle and music level, which only update on first-heard ticks, froze for the whole replay.

Pressing □ after the umpire had called the score always lost the replay's score call.

## Fix

`instant_replay::start` keeps the sounds' tick count running on across the rewind, the same way `rand()` already does (B989). The umpire's word timer stays the serve's, since her voice paces the post-point.

Every netplay peer does the same, because all of them restore at the same tick.

## Reproduced and fixed

Reproduced: yes. Test `a_replayed_point_is_heard` (□ after the score call; every umpire word in the replay must fall on a first-heard tick) failed without the fix. The replay's score call words were on already-heard ticks. It passes with the fix.

The hst-play replay, heard and snapshot tests pass.

## Not verified / not 1:1

- Not compared with the original in PCSX2; the capture launch was stopped by the user. Whether the original's replay plays the umpire's line call and point jingle during the replayed point is from memory of the design (it plays the point with its sounds), not checked.
- Not listened to in a live build. The test checks the sounds are let through the de-duplication, not the audio output.
- A word already sounding when □ is pressed isn't cut at the rewind; it plays on over the replay's start.
- Netplay with an instant replay not run live. The merge gate's netplay tests cover snapshots.

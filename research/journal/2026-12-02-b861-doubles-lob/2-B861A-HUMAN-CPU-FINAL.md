# B861a: doubles lobs beside a human, more death lobs

## Question

B861 found one chaser per lob from existing recordings only. B861a records the original with a human (vpad-driven) and a CPU partner, looks for more death lobs, and looks for a full tie of the two shot records.

## What changed

- `research/journal/2026-12-02-b861-doubles-lob/scripts/b861_lob_rec.py` gained `--human` and `--lob`.
  - `--human` drives player 0 (the human in save slots 3 and 4) through the virtual pad:
    - Outside a rally it presses ✕ about once a second, to serve and skip replays. An earlier version pressed △ there, which switches the replay camera and held the game in the replay. The user spotted it, and those runs lost most of their rally time.
    - In a rally, on a random half of the balls coming to its team, it steers toward the ball and presses △ (lob) when near, with jittered timing. On the other half it stands still, so the CPU partner must take the ball.
  - `--lob` pokes the pressed shot of players 1–3 to lob once their swing countdown starts (as N4a did), so lobs come at both teams. It changes the shot kind only, not who chases.
- `research/journal/2026-12-02-b861-doubles-lob/scripts/b861_lob_scan.py` now prints, per teammate, the contact vsync it first locked onto. It flags TIE when both lock onto the same one, and counts death lobs and ties. Re-scanning B861's captures gives the same results as before (42 lobs, no ties).

No app change.

## Captures

Files are in `context/b861a/run1` and `context/b861a/run2`.

| Capture | Lobs |
|---|---|
| slot 3, seed 2, `--lob` | 103 |
| slot 4, seed 3, `--lob` | 112 |
| slot 3, seed 4 | 17 (2 death lobs) |
| slot 4, seed 5 | 8 |
| slot 3, seed 4, rerun after the ✕ fix (stopped early) | 4 |

Total: 244 lobs. 171 hit at the human + CPU team, 73 at the two-CPU team.

Runs took 6–7 min each. The last set was cut short because the data was enough.

## Results

- **Two-CPU team:** one teammate goes every time. Never both locked on, so no tie.
- **Human + CPU team:**
  - When the human stands, the CPU partner takes the ball.
  - When the human chases, the CPU gives way, with one exception seen twice. Both locked on, with contact frames 15 and 17 frames apart, so not a tie. The human locks on from the baseline (|z| ≈ 12.3). The CPU partner, at the net (|z| ≈ 8.4–8.7) with a short run, locks on 1–3 frames later and hits first.
  - That is the partner spec's human rule (`research/journal/2026-10-19-p11n2-partner/SPEC.md`, "Beside a human"): own run under 2.5 m and more than 1 m nearer the net than the human, so keep it. Not a both-chase bug.
- **"Both pressed" counts** (12, 13, …) in the scan: the human pressed △ without locking on while the CPU partner took the ball. The pressing is the vpad bot's, not the AI's.
- **Death lobs:** 2 more, both hit by P2 toward the opponents' team, each with one chaser.
- **Ties:** none in 244 lobs. B861's app rate predicts about 2.5 ties among the 73 two-CPU lobs, so seeing none is not unusual.

## Conclusion

Confirms B861: one teammate goes for each lob. Both go only when the spec's rules allow it: a tie for two CPUs (never seen), or a CPU nearer the net beside a human (seen twice). No app change.

## Not verified / not 1:1

- No full tie was recorded in the original. The tie rule still rests on the spec.
- Only 2 new death lobs (the vpad bot's mis-hits rarely framed). 3 in all with B861's.
- The vpad human is a crude bot: it steers on x only and presses on wall-clock timing. It is not a real player.
- `--lob` runs change the lobbing players' shot kind by a RAM poke. Who chases is untouched, but the rallies are not natural play.
- The app was not compared with the original lob for lob on these captures. They are wall-clock vpad runs and cannot be replayed.
- The human-beside-CPU "keep it when nearer the net" case is covered only by the partner port's fixtures, not by B861's `doubles_lob` test. Follow-up B869: an app test of a lob at a human + CPU team.

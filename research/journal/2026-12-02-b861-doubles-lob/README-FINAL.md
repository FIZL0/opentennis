# B861: doubles, lob and death lob

## Question

The user reported (2026-12-02) that in doubles, on a lob or a death lob, both teammates run for the ball.

Task: record the original, compare it with the app, fix it if they differ, otherwise change nothing.

## What the original does

Captures were taken with PINE and scanned with `research/journal/2026-12-02-b861-doubles-lob/scripts/b861_lob_scan.py`. A lob is a rally ball whose apex is over 4 m. For each lob the scan reports how far each teammate closed on where the ball ended, how far off each one ended, whether each one pressed, and whether both were locked on at once.

Captures used:

- slot 5's four-CPU match (match_s05): 19 lobs
- the two human + 3-CPU fixtures (1p3goodcpus: 4 lobs, 1p3goodcpus2: 5 lobs)
- a new four-CPU capture made with `research/journal/2026-12-02-b861-doubles-lob/scripts/b861_lob_rec.py`: slot 5 with one word of the AI generator changed after the load, so the match plays differently. 14 lobs, one of them a death lob. Captures are in `context/b861/run1/`.

Total: 42 lobs. On every one, only one teammate goes for the ball. The other holds back and ends 2.6 to 14.5 m from the ball. Both were never locked on at once, and both never pressed.

Beside a human, either the human took the ball and the CPU partner held back, or the reverse.

The seeded capture was stopped at wrap-up, about two thirds of the way in; only what it had logged by then is counted. The recorder logs position, contact branch, countdown and the framed flag, not the movement state the task names: the branch and countdown already show who is going for the ball.

## What the app does

An exploration test (`play::doubles_lob` `explore_lobs`, ignored; env `B861_TICKS`, `B861_CHARS`, `B861_COURT`, `B861_HUMAN`, `B861_LOB`) ran six four-CPU matches of 20k to 60k ticks. That gave 384 lobs, 33 of them death lobs. Human + CPU runs were also made.

On almost every lob, one teammate keeps the ball and the other gives way and follows.

## Why both sometimes go (the tie)

13 of the 384 app lobs end with both teammates near the ball. Each of those is a full tie of the two shot records: the same contact frame (for example both 14108), and both runs 2.5 m or more (2.95 and 4.46).

The partner spec (`research/journal/2026-10-19-p11n2-partner/SPEC.md`, Quirks) says the original's give-way keeps the ball on both sides on such a tie, and that both may press, with the first strike cancelling the other. Lobs make ties more likely, because both teammates' smash searches pick the same contact frame.

## Change

- New `crates/hst-play/src/play/doubles_lob.rs`, with the test `doubles_lob_one_chaser`. It runs a four-CPU match (characters 7, 8, 9, 10, 19100 ticks, which has two ties) and a human player 0 lobbing at a CPU team (12000 ticks). On every lob or death lob at a team, both teammates stay on the ball for more than one tick only on a full tie, and some give-way is seen.
- Test-only accessor `Shared::probe` in `crates/hst-play/src/play/doubles_ai.rs`.
- Scripts: `research/journal/2026-12-02-b861-doubles-lob/scripts/b861_lob_rec.py` and `research/journal/2026-12-02-b861-doubles-lob/scripts/b861_lob_scan.py`.

No gameplay change. The app picks the same chaser as the original. The both-go cases are the original's tie rule.

## Check

- The app and the original both show one chaser on every non-tie lob.
- The app's replay of slot 5's bot match is exact through about tick 7387 (`play::fifty_hz`). That covers 6 of match_s05's lobs, so there the app equals the original tick for tick.

## Scripts

- `research/journal/2026-12-02-b861-doubles-lob/scripts/b861_lob_rec.py`: records the seeded four-CPU capture.
- `research/journal/2026-12-02-b861-doubles-lob/scripts/b861_lob_scan.py`: scans captures for lobs and reports per-lob teammate results.

## Not verified / not 1:1

- No full tie was seen in the original's 42 lobs. The app's rate (13 in 384) would predict about 1.4. So the tie behaviour rests on the spec and on the routine's fixture-proven port, not on a recording.
- Only one death lob appears in the original's captures.
- Human + CPU was checked only on the user's two existing recordings (9 lobs). No new scripted human capture was made.
- The original's lob test uses apex over 4 m. The app uses the shot's lob/framed flag. The two are not the same test.
- The test checks that only one teammate goes outside a tie, not which one: the app replays slot 5's match tick for tick only up to about tick 7387, so its later lobs can't be paired with the original's. Its matches use other characters than slot 5.
- The test's 2.5 m tie limit has 1 cm of slack, because it measures the run with a plain square root, not the routine's PS2 rounding.
- Follow-up B861a: a scripted human + CPU capture of the original and more death lobs.

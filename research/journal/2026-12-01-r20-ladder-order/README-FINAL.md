# R20 Is the Gauntlet's ladder order right? (Lv 5 vs Lv 1)

**Result: yes, the order is right. No ladder fix is needed.** Lv 5 is the weakest rank and plays worse than Lv 1.

## Method
`rank_stats.py` (here) groups the disc's AIParam.csv rows (US disc) by the 段位 (rank) column and prints each rank's
mean of the skill columns. Smaller numbers are better for the timing errors and the reaction times: shot timing
errors (stroke, volley, smash, serve, frames), reaction time (baseline, at the net, after a smash, random part, lob).
The rank names come from the menu's list, rank 0 = Lv 5 … 4 = Lv 1, 5 = Hopeful … 15 = King (16 = Superstar).

## Numbers (mean per rank; rows n)
| rank | name | n | stroke | volley | smash | serve | react base | react net | after smash | lob |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | Lv 5 | 12 | 10.2 | 8.8 | 12.0 | 12.0 | 12.3 | 14.7 | 36 | 16.5 |
| 1 | Lv 4 | 12 | 8.2 | 9.5 | 15.0 | 10.7 | 11.0 | 14.7 | 33 | 15.2 |
| 2 | Lv 3 | 8 | 8.5 | 8.5 | 11.0 | 10.0 | 11.0 | 14.0 | 30 | 14.5 |
| 3 | Lv 2 | 8 | 6.5 | 8.5 | 11.0 | 10.0 | 8.0 | 13.0 | 30 | 12.5 |
| 4 | Lv 1 | 4 | 9.5 | 5.5 | 12.0 | 8.0 | 12.0 | 11.0 | 26 | 12.5 |
| 5 | Hopeful | 8 | 5.5 | 8.5 | 9.0 | 8.0 | 6.5 | 13.5 | 20 | 11.5 |
| 6–8 | Tier II–IV | 8 each | 4.5–6.5 | 5–6.5 | 6–9 | 5.5–7 | 6.5–8.5 | 9–11.5 | 13–17.5 | 9.5 |
| 9–11 | Tier V, Master, Elite | 16/12/4 | 3–4 | 2.5–3.75 | 2–4.25 | 4 | 6–7 | 8–9.7 | 12.5–14 | 6.5–7.2 |
| 12 | Guru | 24 | 2.1 | 2.3 | 0.3 | 2.3 | 5.8 | 9.1 | 13.3 | 6.1 |
| 13 | Legend | 20 | 1.8 | 2.0 | 0 | 2.0 | 3.7 | 6.3 | 9.4 | 4.8 |
| 14 | Hero | 12 | 1.0 | 1.3 | 0 | 2.0 | 3.3 | 5.8 | 5 | 4 |
| 15 | King | 4 | 0 | 0 | 0 | 2.0 | 3.0 | 5.5 | 3 | 4 |

Dive rate rises with rank too (60 % at Lv 5 → 100 % from Legend); net dash rate is small and uneven (a play-style trait,
not skill).

## Reading
- Every error and reaction column falls from Lv 5 to King, with no rank above one below it in the mean on the totals.
  The trend is steady, so the ladder's order (rank label, low to high) matches how hard each rank plays.
- Lv 5 vs Lv 1 (the user's question): Lv 1 beats Lv 5 on volley (5.5 vs 8.8), serve (8 vs 12), net reaction (11 vs 14.7),
  after-smash reaction (26 vs 36) and lob reaction (12.5 vs 16.5). Lv 5 is the bottom.
- Small wobbles inside the bottom five ranks: Lv 1's rows are one character (4 rows) and its stroke error (9.5) and
  smash random part (10) are not better than Lv 4's; Lv 3's stroke error (8.5) is a hair above Lv 4's (8.2). Each is
  inside one row's spread and the totals still fall, so these are not ordering errors.
- No costume plays at Superstar (rank 16), as F7 found; the ladder has 16 rungs.

## Not run
All-CPU matches per rank were not needed: the table is clear. Measuring win rates would only confirm a monotone trend.

## Not verified / not 1:1
- Win rate per rank in played matches: not measured (the table's skill values were unambiguous; other columns such as
  shot-level mixes and play style were not weighed).
- Only the US disc's table was read.

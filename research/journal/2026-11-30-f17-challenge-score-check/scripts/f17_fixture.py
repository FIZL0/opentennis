#!/usr/bin/env python3
"""F17: turn research/journal/2026-11-30-f17-challenge-score-check/scripts/f17_challenge_match.py logs into the fixture challenge_career's test reads.
Usage: f17_fixture.py log.txt... > fixtures/challenge/f17_ratings.txt
One line per log: `rating0 rating1 sum0 sum1 games winner : a-b a-b ...`: the two Match Ratings the original stored (RAM, the
Stats screen's "Match Rating/100 pts"), the score sums and games counted when the log starts (a save state's, after
any F17_POKE32), the side that won the match's set, then each game's point counts as they stood when the game ended, in order. Only games up to the
match's end count (the final point's instant replay after it re-scores the same point)."""
import re, sys

LINE = re.compile(r'points \((\d+), (\d+)\) games \((\d+), (\d+)\) sets \((\d+), (\d+)\) deuce \w+ sums \((-?\d+), (-?\d+)\)')
for log in sys.argv[1:]:
    start, games, prev, read, over, winner = None, [], None, {}, False, None
    for line in open(log):
        if line.startswith('READ'):
            _, a, v = line.split(); read[a] = int(v)
        elif not over and (m := LINE.search(line)):
            a, b, g0, g1, s0, s1, sum0, sum1 = map(int, m.groups())
            total = g0 + g1 + 100 * (s0 + s1)  # a set win resets the games
            if start is None: start = (sum0, sum1, g0 + g1)
            elif total > prev: games.append(f'{a}-{b}')
            prev = total
            over = s0 + s1 > 0
            if over: winner = 0 if s0 else 1
    if start is None or winner is None or 'ec067c' not in read: sys.exit(f'{log}: no sums, no match end or no READ lines')
    print(read['ec067c'], read['ec0710'], *start, winner, ':', *games)

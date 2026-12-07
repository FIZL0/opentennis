# F97 — Daily challenge rolls over at US Eastern midnight

The daily day (seed and leaderboard record names) is now the America/New_York date instead of the UTC date. User
confirmed 2026-12-06: follow daylight saving, not a fixed EST offset.

- `net::daily::eastern_offset(secs)`: -4 h from the 2nd Sunday of March 07:00 UTC (2 AM EST) to the 1st Sunday of
  November 06:00 UTC (2 AM EDT), else -5 h. Computed in code (civil-date helpers), no tz crate.
- `eastern_day_of(secs)` beside `day_of(secs)` (plain UTC, still used by the bug report); `today()` uses the Eastern one.
- `next_reset(secs)`: the next Eastern midnight. A switch is at 2 AM, so the offset at midnight is read an hour after
  the EST guess (midnight + 5 h), which is still on the same side of the switch.
- `reset_time(now, offset, clock12)` now takes the current time and shows the local time of the next Eastern midnight;
  the page's `reset_offset(now)` reads the player's zone at that moment (chrono / JS Date as before).
- `reset_in` counts down to `next_reset`: 23 h on the March switch day, 25 h on the November one.

Tests (`tools/check.sh -p hst-base daily`): rollover just before/after 05:00 UTC (winter) and 04:00 UTC (summer), the
year end, both 2026 switch days and their midnights, Sunday rule for 2025–2027, reset_time for New York, Los Angeles,
London (incl. March's gap weeks), Tokyo and India in both seasons, reset_in on both switch days.

Effect on the day of the switch: players who already played the UTC day 20261206 before 05:00 UTC see the same day
string again until Eastern midnight, so no one loses or gains a run; boards keyed by the day string carry over.

## Not verified / not 1:1

- Not a gameplay port: nothing to check against the original game (the Daily challenge is ours).
- The DST rule is the current US one (since 2007); dates before 2007 would use the wrong switch days (no daily boards
  exist then, so it doesn't matter).
- The page's live text wasn't checked on screen; the strings come from the unit-tested functions.

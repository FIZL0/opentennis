# F58 Daily challenge rework, part 1

## What changed

- The Daily page (Online > Daily, and Team up's daily over the lobby) is laid out like the Challenge page.
  - A "Daily Challenge" title bar.
  - Left side: today's heading and date, a short description, Singles / Doubles pills (□ / Tab switches them; Team up shows "Team run" instead), five tier cards tagged WON / LOST / NEXT, Play and Leaderboard pills, and a status line.
  - Right side: a Match conditions panel (format, length, court, umpire, rank), plus a card for each player on the other team with a 3D preview and full stat bars.
  - With the Leaderboard row selected, the panel shows the day's board for the mode on screen.
  - A button legend sits along the bottom.
- ✕ on the next tier (or on Play) opens the normal roster before every tier, the way the Gauntlet does.
  - The player can pick any disc character or any mod character installed on this machine, in any costume. Their last pick starts out selected.
  - The tier's computer players sit locked in the other team's seats.
  - Mod characters and costume packs from another machine are closed.
  - A Random card is drawn when the tier launches.
  - If the player's look matches a computer player's or the partner's, that costume moves on to the next one.
- New Doubles daily, offline: the player plus a computer partner (picked right after the player's own pick), or a second local human.
  - The second human takes the seat with ✕ on their own controller, on the page or on the roster, and leaves it with ○ before they pick.
  - In Friends here, player 2 is already seated.
  - The Doubles daily has its own run per day, saved beside the singles run in the daily save, and its own entries on a separate Doubles leaderboard.
  - Team up's team runs stay on the Singles board, as before, so older versions still share their board.
- Board entries carry the mod characters' names when a mod character played, and the board shows those names.
- Day seeds are unchanged ("hst-daily/1/<day>" for singles, the team seed for doubles and team), so every version gets the same tiers on the same day.
  - The Singles board's records keep their old keys.
  - The Doubles board uses new keys.
- Team up's daily (the host's team run over the lobby) still works.

## How it was checked

- New tests in `daily_challenge/tests_pick.rs`:
  - A snapshot of the 2026-12-01 singles tiers (foe, costume, court, umpire, stats) and team pairs, so a changed seed fails.
  - The Doubles daily's own run and board, kept apart from Singles and Team.
  - A mod character played in a costume, with its name on the entry.
  - A second human taking and leaving the partner seat.
  - ○ from the roster back to the page.
  - The legend.
- The hst-base daily tests are updated for the two boards.
- The co-op team daily test is rewritten for the roster flow.
- `tools/check.sh -p hst daily`: 15 passed.
- Also passing: co_op, contest, gauntlet, challenge, clubhouse, team, legend, back, previews, main_menu (509), and hst-base daily.
- Screenshots of the singles page, the doubles page and the doubles leaderboard at 1280x720 and 960x720 (4:3) are in `context/f58/run1/` (not committed).
  - Compared by eye with the Challenge page (challenge-list) at 16:9: same layout.

## Not verified / not 1:1

- The original game has no Daily challenge. This page is our own front-end design, so there is nothing to match 1:1.
- The leaderboard was only seen with the HST_MENU sample data, not against live pkarr records.
- Posting to the new Doubles board keys is covered by unit tests only.
- A full Doubles daily match with a second human on a real controller was not played. Only the menu flow is unit-tested.
- Long names on the leaderboard scroll as a marquee instead of fitting their column.
- Mod characters only show on the board as names. Players on another machine who don't have that mod see the name but no face.
- A Friends here doubles run started on an older version the same day stays a Team up run after the upgrade, so that day only, the Doubles daily starts a fresh run beside it.
- A Doubles board entry shows the characters from the run's last tier.

## Follow-ups

None filed.

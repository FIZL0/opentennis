# V5: release 2.0.0

Version 2.0.0, a major bump chosen by the user in the task text. The release covers 963 non-merge commits since
v1.10.0; the v1.11.0-beta.1 pre-release is skipped by release.sh, so 2.0.0 is the first release after 1.10.0 in
its notes.

- The automatic Claude rewrite of the commit subjects gave 85 "New in" lines. The task asked for a short plain list
  of what players see, with no internals, so `tools/release.sh` gained `HST_RELEASE_NOTES=FILE`: FILE's "- " lines
  become the "New in" list instead of the generated one. The 16-line list below was written by hand from the
  generated one.
- Worktree HEAD equalled origin/main (5cb107e5, B924 merged) before the release, so everything on main is included.
  The branch carried one commit on top of it, a8711dc7, which adds `HST_RELEASE_NOTES`.
- `HST_RELEASE_NOTES=<list> tools/release.sh 2.0.0 publish` from this worktree, as V1, V2 and V4 did. release.sh
  pushes the task branch and publishes the GitHub release.
- Result: `gh release view v2.0.0` shows it published as Latest (not draft, not pre-release) with 16 assets at 2026-12-05 03:45 UTC; Cargo version 1.11.0-beta.1 → 2.0.0 ("Release v2.0.0", dc48082b dev stats); the FIZL0/apps source rebuild was triggered.

## Notes as published

- New main menu: big colour tiles that zoom into the screen they open, with a court backdrop that changes every half minute.
- Challenge mode: numbered matches in classes with set opponents, courts and rules. Win to unlock characters, costumes, courts and umpires.
- Gauntlet mode: beat computer players one after another, each a rank harder, until you lose. Singles or doubles.
- Tournament mode: draw a knockout cup for your friends and play it match by match, singles or doubles teams.
- Daily challenge: one tough five-match run a day, the same for everyone, with an online leaderboard.
- Online Team up: play Gauntlet, Challenge or the Daily challenge with a friend against the computer.
- Online tournaments: everyone sees the same bracket and watches the other matches live.
- Online lobbies are quicker to find and join, and your lobby code stays the same all session.
- Character select: add computer players to empty slots, move players between slots, and pick Singles or Doubles from the Play menu.
- A free controller can take over a computer player's seat mid-match from the pause menu.
- Continue shows your saved matches and tournaments as cards, and replays your last match.
- The ball spins in flight, players cast sharp shadows, and the courts' crowds, plane and fish come to life as in the original.
- Sharper Game, Set, Match! and result banners at any resolution.
- Controller rumble is on by default.
- Settings → Save Bug Report saves one file that helps fix a problem.
- Fixes for phones (Safe Area, touch controls covering the menu), Adreno GPUs and the iOS and Android builds.

## Not verified / not 1:1

none (release only; no gameplay change)

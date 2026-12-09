# V10: release 2.3.0

Version 2.3.0, a minor bump (not patch): new features landed since v2.2.0 (published 2026-12-07 03:31 UTC). They are
the five-grade handicap with a sweet-spot assist (F105a) and the handicap sheet on the player card (F105b), in-match
pop-ups and score digits in the game's own lettering (F100, F102), player card ribbon names (F101), Daily rollover at
midnight US Eastern (F97), Everyone's stats offering S after A (F96), and Local instead of Just me (F106). On top of
those come the fixes B965–B979 and M213. The test and tooling work T129–T147 is left out of the notes.

- The project keeps its version in the workspace Cargo.toml and releases with `tools/release.sh`. It has no
  CHANGELOG.md: release.sh writes the "New in" list from the commit subjects, so the brief's CHANGELOG step does not
  apply.
- Worktree HEAD equalled main and origin/main (ccfda80f, "plan: add V --now") before the release, so everything on
  main is included.
- `CARGO_BUILD_JOBS=4 HST_RELEASE_NOTES=<list> tools/release.sh 2.3.0 publish` from this worktree, as V5, V7, V8 and V9
  did. The first try succeeded. The list below was written by hand from the commit subjects; the test-infra, plan,
  journal and wip commits are dropped, and anything naming mods is dropped too. That is why the HD pack texture
  coverage (F103) and the character makers' test mode (F104) are left out. The release commits are "Release v2.3.0"
  (93901d1f) and "Dev stats for v2.3.0" (6add80fa).
- Result: `gh release view v2.3.0` shows it published as Latest (not draft, not pre-release) with 16 assets at
  2026-12-07 23:43 UTC; the release-triggered pages run (47947082635) gave passed; Cargo version 2.2.0 → 2.3.0;
  the FIZL0/apps source rebuild was triggered (run 47947083447).

## Notes as published

- Handicap: each player now has five grades (Serve, Stroke, Volley, Impact, Footwork) and a sweet-spot assist. Press triangle on a player's card to open the handicap sheet; the card shows what changed and who set it, and the stats screen marks handicapped players.
- In-match pop-ups (Game, Set, Match Point, Ace calls, serve speed and more), Start the Match!, the result rows and the score digits use the game's own lettering.
- Player cards: names sit on a ribbon along the card, stats line up, and the face rings show whole heads. The stats screen has a shorter header with the face rings lined up on both sides.
- Daily challenges roll over at midnight US Eastern time.
- Everyone's stats offers S after A, with every player at S in all five categories.
- Online lobby: it keeps one size however full the room is, scrolls when there's too little room, and in Find a lobby a few lobby cards grow to fill the page, with the lobby bar and Join above the bottom line.
- Menu Size Auto follows the window smoothly as you resize it, and menus show at 80% on a 4K fullscreen desktop.
- Main menu: Enter picks the highlighted tile, N or a controller's Start opens Settings. Mode pages say Local instead of Just me, and Controllers has the same blue title band as the other menus.
- Fixes: no old court picture when fading back from the player close-up, no faint stripes in white menu lettering, the ball's outline ring shows in front of water on custom courts, and no more crash at the main menu on Mali-G57 Android phones.

## Not verified / not 1:1

none (release only; no gameplay change)

# F27: Gauntlet and Challenge "Open to online"

A solo Gauntlet or Challenge page can open its run to online: a buddy joins from the lobby and plays doubles with you
against the computer. Built on F34's team-up line-up (concept K5).

## What landed

- **The △ button**: legend "Open to online" on Gauntlet's Setup and Ladder pages, and on Challenge's match list (solo
  pages only). It hosts a team-up lobby already set to that mode, with the same room code and invite as any Online
  lobby. New effect `Fx::Open(mode)` reads online.txt, then `open_host` hosts the lobby. `Room::team` is set at host
  time (`Team::open`), so only one network is started.
- **Into the lobby**: the host goes through the online select into the lobby as usual. The lobby's Start opens the
  page for the team.
- **The run stays the host's**: `Team::own` on the host, the run wire's `own` flag on guests. Gauntlet: the host's kept
  run (singles or doubles, whichever format the pages were on) continues; saves go to the host's solo run and best,
  never the team best. A guest's Gauntlet save is untouched and shows no best. Challenge: the host's progress picks and
  takes the result; a guest's save is left alone (result marked uncounted).
- **While open**: the Gauntlet run climbs its own format's ladder with disc characters only, since every machine has
  those. A run whose next computer player is a mod character is redrawn from the rung's disc characters when the
  lobby's Start opens the pages.
- **With a buddy in**: host and buddy play one side against two CPUs.
  - Singles Gauntlet: the rung gets a second CPU, another character of the same rung (not the first CPU's, not yours),
    drawn from the run seed (`second_foe`).
  - Doubles Gauntlet: the computer partner is replaced by the buddy, and plays again if the buddy leaves.
  - Challenge doubles: the buddy is the partner (F34's code).
  - Challenge singles: now offered and played as doubles. The match's CPU appears twice, the second in its next costume
    (`as_doubles`), and the two CPUs are never in the same look.
- **No buddy**: if the host presses Play with nobody joined, the lobby is left and the match is played alone exactly as
  before, run kept. ○ on the team Ladder goes back to the lobby (run kept, not given up). Leaving the lobby returns to
  the Gauntlet or Challenge page it was opened from, with the network off.
- **Code**: new `crates/hst/src/play/main_menu/online/open.rs` and `open_tests.rs` (6 tests). Small hooks in
  `online/team.rs`, `online.rs`, `gauntlet.rs`, `gauntlet/step.rs` and `challenge_screen.rs`. Glossary term "Open to
  online".

## Tests

`tools/check.sh -p hst` with filters `open::`, `team::`, `gauntlet`, `challenge`, `online` and `legend`: all pass.

## Not verified / not 1:1

- The task's check was not run: two `hst` instances on one machine, host opens to online, guest joins by code, same team
  against two CPUs, in sync to the end, for both Gauntlet and Challenge. Runner tasks don't launch the game's UI (the
  game is launched live only when the user asks), so the flow is covered only by unit tests on the menu state
  (line-up, run wire to guest, saves). The match itself uses F34's line-up and the same netplay as online cups, unchanged
  here.
- Design choices (front-end, ours to design, not from the original):
  - The second CPU of a singles Gauntlet rung is another character of that rung.
  - A singles Challenge match's CPU plays twice (next costume), and its CPUs keep their singles AI rank and setup.
  - Mod characters don't appear on the host's Gauntlet ladder while the run is open to online; the ladder is the disc
    ladder, and a mod next opponent is redrawn.
- No screenshot of the legend. Only the legend gained an entry, which the existing legend layout handles; the
  aspect-ratio rule is covered by that layout, not by a new screen.
- Challenge grade limits are not enforced on the lobby picks (as in F34).
- "If no buddy joins, play goes on as now" is read as: the host's Play with nobody in leaves the lobby and plays alone,
  so a buddy can't join that match afterwards (they can when the host opens it again).
- Spec review (fresh reviewer, diff + brief): fixed the guest's `own` flag in `team_kept` (now set from the wire, not
  OR'd), limited the same-look costume bump to lobbies opened to online, kept F34's Back labels; the mod-foe redraw
  stays (a guest can't load a mod character the host has). The second CPU's look comes from the host's line-up, which
  every machine uses, so it can't desync.

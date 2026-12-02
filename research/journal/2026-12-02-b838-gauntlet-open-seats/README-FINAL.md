# B838 Gauntlet lobby: open to online, computer seats 3 and 4

## What
Gauntlet lobbies open to online now show seats 3P and 4P filled with the next
rung's two computer players, with their characters and costumes as the match
will play them. Only seat 2P stays open, so one buddy can join. Nobody else can
take seats 3P/4P. Once the buddy is in, the lobby says it is full (user
2026-12-02).

## How
- `Menu::open_foes` / `open_seat_foes` (`crates/hst/src/play/main_menu/online/open.rs`)
  seat the foes from the host's lobby every frame while it is up (team-up tick),
  using the existing seat-a-computer-player lobby command.
- They are re-sent when the run moves on or someone changes them. The guard is
  the room version the host last sent at (`Team::seated`).
- A mod character foe is drawn again from the rung's disc characters. A singles
  run's second foe is another of the same rung (same rules as the lobby's Start
  and line-up).
- No run yet (opened from Setup): the seats show a preview from the Setup page's
  start rung. The run's own draw replaces it once the run starts.
- `lobby.rs` (`gauntlet_seats_word`): the Start line reads "· 1 seat open" while
  waiting and "· Lobby full" once the buddy is in.
- Locks: a guest's Swap team never lands on a Gauntlet lobby's computer seat.
  The host's △ / ✕ / L1-R1 on 3P/4P are turned away. A person the host carries
  into 3P/4P is swapped back to 2P.
- The relay already refuses a joiner when no seat is open ("not enough open
  seats"), so only one buddy fits. A joiner bringing two local players is refused.
- New `HST_MENU=lobby-gauntlet` sample for shots.

## Tests
`open_tests` `gauntlet_lobby_seats_the_next_rung` and
`gauntlet_setup_lobby_seats_the_start_rung`. `tools/check.sh -p hst` passes.

## Checked
Shot at `context/b838/lobby.png` (not in git): 1P Kaito, 2P Sunny Day, 3P JJ and
4P Jun as Computer, Start reads "4 of 4 ready · Lobby full".

## Not verified / not 1:1
- Front-end and online lobby only. The original has no online, so there is
  nothing to verify against the game.
- The second-joiner refusal is covered by the room having no open seat. The
  relay's own refusal rule lives in `hst-base` and was not exercised end to end
  over a real network here.
- With no run yet, the seats show a preview that changes when the run begins,
  since its seed is drawn at the start.
- The host's legend still shows its usual hints on 3P/4P, though those presses
  are turned away.
- Between matches, a computer partner standing in for a buddy who left keeps
  seat 2P. This is existing team-up behaviour, unchanged.

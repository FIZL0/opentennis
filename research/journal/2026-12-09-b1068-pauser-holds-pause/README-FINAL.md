# B1068 Pause menu: only the pauser works it, for the whole pause

## Before

`crates/hst/src/play/menu/pauser.rs` (main): the pauser alone worked the pause menu for a 30-tick guard (half a
second). After that, everyone's presses counted. The screen drew a pill "P2 paused" over the dialog, a second
tinted hand next to the menu's own white hand, and the top bar said "Paused".

Reproduced: yes. The old test `guard_lets_only_the_pauser_for_half_a_second` asserted all seats were free after the
guard, and the shot shows the pill and two hands.

Before shot: `context/b1068/before.png`, taken with
`HST_PAUSE=4 HST_PAUSE_BY=2 HST_WEATHER=0 tools/shot.sh … --play --pads k,0,-,- --shot-at 6`.

## After

- `pauser.rs`: no guard. `Pauser::lets(seat)` is true for the pauser's seat, or for a device no seat holds. A new
  `pauser::gate(by, open, seat)` is used by the `menu.rs` step for the keyboard, for the pointer (on the keyboard's
  seat), and for each pad by its seat, Start included, so nobody else can resume either.
- The pause menu's own hand is tinted with the pauser's colour lifted halfway to white (`pauser::tint`), so the grey
  hand reads.
- The top bar shows a "P1..P4 paused" label, 24 px high, on the left. It is laid out with the bar's Span anchor, like
  "Paused", and drawn in the seat colour itself (main_menu COLOURS: 1P pink, 2P orange, 3P blue, 4P green).
- The tag pill, the second hand and the dialog's offset under it are gone.
- One person: unchanged, since there is no pauser to lock to.
- Online: a peer's pause still sets the pauser (netplay is unchanged), so the same gate holds the local players.

After shots: `context/b1068/after.png` and `context/b1068/after-top.png`. They show an orange "P2 paused" top left,
one orange hand, and no pill.

## Tests

`tools/check.sh -p hst pauser`: 4 pass. `play::menu`: 18 pass.

- `pauser_holds_the_menu_for_the_whole_pause`
- `pauser_only_with_two_people`
- `pauser_from_a_peer_and_its_colours`: a peer's pause keeps the pauser after 600 ticks; checks the drawn words, the
  hand, and that no pill is drawn.
- `pauser_others_cannot_work_the_menu`: after 60 ticks, up/down/✕/○/Start from 1P, 3P and 4P change nothing. 2P's
  down and ✕ do work.

## Decisions

- A device no seat holds still works the menu. The brief only locks devices that belong to another seat.
- The hand uses the lightened colour, because the hand image is mid-grey. The words use the plain seat colour.

## Not verified / not 1:1

- This is our own front-end feature, so there is no original to match.
- The test drives the menu's tick through the same gate that `step` uses. It does not run the full Bevy step system
  with real gamepads, since that needs the whole match world.
- The Settings and Controllers screens opened from the pause read their own input (`pause.rs`) and are not
  seat-locked. Controllers needs every pad to join a seat.
- The online path was not run live (it needs two machines). It is covered by the peer-pause unit test.

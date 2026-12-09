# B1007 Touch: Settings pill on the character select and the online lobby

## Problem

On a phone, Settings couldn't be opened from the character select or the online lobby. Only a controller's R3 or
the keyboard's O reaches it. The touch pad has no R3, and the legend's "Settings" hint isn't tappable.

## Reproduced

Yes. Before the change, `HST_TOUCH=1 HST_SIZE='852 393'` shots (`tools/shot.sh`, `HST_MENU=chars` and `lobby`) in
`context/b1007/before/` show no Settings button on either screen, only the R3 legend hint.

Test first: `crates/hst/src/play/main_menu/settings_pill/tests.rs` (`the_select_pill_opens_settings`,
`the_lobby_pill_opens_settings`) failed on main's code with "no Settings pill".

## What changed

- New module `crates/hst/src/play/main_menu/settings_pill.rs`: a "Settings" pill. Tapping it sends the Settings key,
  the same press as O or R3, so it follows the existing Settings-key rules: not while typing a name, not with a
  prompt open or a card carried, not over the Mode menu.
- It shows only on a touch screen (touch pad in the menus' layout, or a touch web page) and only where the
  Settings key would work. Off touch nothing changes (`no_pill_without_touch`).
- Local select: the pill sits right after the title, and the "who's playing" chip goes after it.
- Online lobby and online select: the pill sits left of Copy link in the lobby's top bar, which already drops
  under the pad's top row. On a touch screen that bar keeps a fixed slot for it; the code pill gives way first
  (down to the code alone, no caption or chip), so it also fits on a 4:3 tablet (the spec review found it vanished
  there at first; tests now cover 1024x768 and 1180x820, after shots `context/b1007/after/tablet-*.png`).

## Decision: not beside the Mode pill

The brief said "beside the Mode pill" on the select. I didn't do that. On a phone the pad's top row (L1/R1
"Costume" at the right end, Select/Start at the left) sits over the select's top bar ends. R1 lands on the Mode
pill, and a pill beside it would sit under L1. So the pill goes right of the title, in the row's empty middle.
Desktop and controller players keep the legend key. The pill doesn't show for them, and the lobby's top bar has
no room for it on 4:3.

## Tests and shots

- The 4 `settings_pill` tests pass (`tools/check.sh -p hst settings_pill`). The whole `main_menu` filter passes
  (775 tests).
- After shots: `context/b1007/after/chars.png`, `chars-online.png`, `lobby.png` (in `context/`, not here).

## Not verified / not 1:1

- The local select shot uses the keyboard seat, because `HST_MENU` runs read no pads. So the pad's L1/R1 had no
  words there. The claim that L1/R1 would cover the Mode pill comes from the lobby shot's key positions, not from
  a shot of a touch seat on the select.
- A player-moved touch layout (drag-to-edit) can put keys anywhere. The pill is checked only against the default
  layout in the shots, not against each key.
- Menu and front-end don't have to match the original (PLAN.md). There was nothing to match against.
- Not tried on a real phone.

## Follow-up (pre-existing, filed separately)

On a phone, the local select's Back pill and Mode pill sit under the pad's top-row keys (Start, R1).

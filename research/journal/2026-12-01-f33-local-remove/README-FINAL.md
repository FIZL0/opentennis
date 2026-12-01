# F33 — Local select and Ready to play?: 1P removes another player with □ or the card's Remove pill

## What landed

- On the local character select and on Ready to play?, 1P can remove another player (a person or a computer player) with □ (Tab on the keyboard), or with a tap on the card's Remove pill. This is the online host's remove, brought to the local screens.
- The card 1P is on is the Ready to play? plate 1P is on, or the select's card 1P went up onto with F31b's ↑ (`Menu::hovered_card`).
- A card is removable (`card_removable`) on a local free match, when it is not 1P's own slot, and it is either a person (their controller) or a computer player that has picked.
- `remove_target` gives the slot. `remove_card` does the removal:
  - A person: `drop_seat` frees the controller and its name, and the slot goes back to the computer. A new ✕ can take it over.
  - A computer player: its pick is undone.
  - On Ready to play?, the screen returns to the select, since someone must pick again.
- `remove_step` handles □. `remove_tap` handles the pointer.
- `card_remove::hint` is now the one source of the band's Remove/Kick hint, for both the online host's lobby and the local cards.
  - Online: △ Remove / Kick on the focused card, unchanged look.
  - Local: □ Remove, in the driver's button art. The keyboard shows Tab.
- `raise_taps` moves the pills' taps above the plates' own taps, so a tap on a pill is not taken by the plate under it.
- Online, the host can now also click or tap the Kick/Remove pill on its card. The tap plays the host's △ on that card (`lobby_remove_tap` in `online/arrange.rs`). Locally, the tap is the remove.

## Look

- Legend: □ Remove on a hovered removable card, on the select's card row and on Ready to play?.
- The band's Remove/Kick pill is in `roster/band.rs` and takes a tap (`pointer::Act::Drop(p)`).
- `HST_MENU=confirm-remove` and `HST_MENU=select-remove` shot presets (`card_remove::demo`, called from `demo`).
- Shots `context/f33/confirm-remove.png` and `context/f33/select-remove.png` (1280×720) looked right: a "Tab Remove" pill on 3P's and 2P's band, and the legend reads Tab Remove.

## Code

- `crates/hst/src/play/main_menu/card_remove.rs`: the new module (`hovered_card`, `card_removable`, `remove_target`, `remove_card`, `remove_step`, `remove_tap`, `hint`, `demo`).
- `menu_chars_step.rs` (`chars_step`) and `menu_confirm_step.rs` (`confirm_rows_step`): one hook line each.
- `pointer/point.rs`: `Act::Drop` arms.
- `main_menu.rs`: the `mod` line and the demo call.
- `legend.rs`, `roster.rs`, `roster/band.rs`, `roster/card.rs`.
- `online/arrange.rs`: `lobby_remove_tap`.
- Tests: `tests.rs` (one line) and `tests/card_remove.rs`.

## Checked

- `tests/card_remove.rs`:
  - In doubles, 1P's □ on 3P empties the slot and frees the pad. The pad joins again with ✕.
  - A computer player can be removed.
  - 1P's own card can't be removed.
  - Tab and the pill tap both work on the select.
- `tools/check.sh -p hst main_menu`: 462 passed.

## Not verified / not 1:1

- This is a front-end feature with no counterpart in the original. The menus are ours to design (PLAN.md), so there is no PCSX2 comparison.
- Locally there is no empty slot state. A removed slot becomes the computer's again. 1P can pick for it, or a new controller can take it. This is the local equivalent of the online open seat, which fills with a computer at Start.
- A removed person's controller rejoins with ✕ into the first computer slot, which may not be the slot they left.
- Shots read no pads, so the empty 3P/4P cards in the select shot show the normal "Connect a controller to join" prompt.
- No confirm prompt locally: the online kick asks first because it drops a person off the net; a local removal is undone by the player pressing ✕ again, so it happens at once.
- A computer that hasn't picked yet can't be removed: on the local roster it is already an open slot (the open card, or 1P picking for it), so there's nothing to take off.
- The online host's Remove / Kick pill now takes a tap too (the pill and its tap are one shared piece of band code).

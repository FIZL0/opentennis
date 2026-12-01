# B796 Controller takeover prompt in an unfocused online window

Follow-up of B795. While online, a controller's presses reach only the focused window (native builds; the browser build
counts as always focused). The takeover prompt ("Controller detected, use it for 1P?") could still open in a window
behind another one, where its Yes/No could not be answered by the pad.

## Fixed

- `crates/hst/src/play/main_menu/takeover.rs`: the prompt's "may ask here" check now also requires that a pad's press
  would be heard (B795's rule: online and unfocused means not heard). So it no longer opens in an unfocused online
  window, and a prompt already up closes if the window loses focus while online. Offline menus are unchanged.

## Checked

- Test `online_asks_only_in_the_focused_window` (`tools/check.sh -p hst takeover`): 7 passed.

## Not verified / not 1:1

- Not tried live with two windows on one machine. Unit test only; the focus flag itself is B795's and was tested there.
- Front-end behaviour: there is no original to match here (menus are ours, per PLAN.md).

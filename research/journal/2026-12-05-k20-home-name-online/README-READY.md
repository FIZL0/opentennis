# K20 — Name and online settings on the Clubhouse home (concept)

State: READY. Needs the person's pick between A, B and C before anything is built.

## Problem

The Clubhouse home (F53/F77) has the Online toggle top left, the mode tiles, and the Settings / Donate / Quit pills
top right. It shows no player name and has no way into online settings.

The name and Relay still exist in Settings › Online & Mods (F55, `online/settings.rs`), together with Chat and
Netplay Delay, but nothing on home points there.

- The online name lives in `online.txt` (`Online.name`, default "Player"). The Daily challenge already posts that
  name (`daily_challenge.rs` reads the net.cfg name). F85 will prompt for it while it is still "Player".
- `names.rs` is a different list (`names.txt`, the 6-letter seat tags on character select). It is not the online name.

## Screenshots

Taken headless with `tools/shot.sh`: `HST_MENU=main` at 1280×720 and 844×390, and `HST_MENU=name` for
Settings › Online & Mods. They stay in the session scratchpad and are not committed.

## Options

Concept page: https://claude.ai/artifact/GDWS4HvbZ1B2dch3YRNHmf

- **A (recommended):** a name chip pill left of Settings (dot + name; "Set your name" in gold while the name is
  "Player"). Tapping ✕ or the chip opens a small Profile pop-up with Name (same name keys as Settings), Relay, and
  "More online settings ›" to Settings › Online & Mods.
  Files: `home.rs`, `clubhouse.rs`, `clubhouse/layout.rs`, new `clubhouse/profile.rs`, `online/settings.rs`, `legend.rs`.
- **B:** no new home control. The name shows over the pads/disc line bottom right. Settings' Online & Mods splits
  into an Online tab (Name, Relay, Chat, Netplay Delay) and a Mods tab.
  Files: `options.rs`, `online/settings.rs`, `clubhouse/bar.rs`, `legend.rs`.
- **C:** a profile card under the Find a lobby / Mods tiles (name big, Relay and Chat, with Edit name and Online ›
  buttons).
  Files: `home.rs`, `clubhouse.rs`, `clubhouse/layout.rs`, new `clubhouse/profile_card.rs`, `online/settings.rs`.

## Why A

- The name is always visible.
- Online settings are two presses away.
- It is one small pill, and it does not bring back the player card that K10 dropped.
- There is one name (`online.txt`), edited from one keyboard by the chip, by Settings, and by F85's Daily prompt.

## Keep in step with F85

Whichever option is built, F85's prompt and the home control must open the same name keys and save the same
`online.txt` name.

## Not verified / not 1:1

- The mock-ups are drawn over real screenshots. They are not built.
- The menus are ours to design (PLAN.md), so nothing is compared to the original.
- The phone mock uses an 844×390 window on desktop, not a real phone.

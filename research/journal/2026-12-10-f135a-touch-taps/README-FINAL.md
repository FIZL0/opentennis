# F135a — every legend action has a tap on touch screens

Task: with the touch menus' face buttons going away (F135), every action they held needs its own tappable button. User note 2026-12-10: the roster needs a visible, obvious Favorite button for the highlighted character on touch.

## What changed (crates/hst/src/play/main_menu/)

- `touch_reach_tests.rs` (new, included from `legend.rs`): `every_legend_action_has_a_tap` walks 20 screen states (roster singles/doubles, Gauntlet setup/ladder/over/roster, Challenge list/roster, Tournament setup/six/standings/pick, Daily, Ready to play?, umpire pick, Controls, Assign, online lobby, Continue, Clubhouse) at three touch sizes (852x393 with notch insets, 874x402, 1180x820). For each legend action (△ □ L1/R1 L2/R2 Select Start R3 L3) it needs a drawn hit that a tap finds (not under a later hit) and that leaves the menu exactly as the button press does. In the lobby, rows scrolled off count once scrolled to the foot. `roster_card_has_favorite_rename_and_leave_buttons`: the Favorite button is at least 32 units and toggles the favorite; Rename and Leave take taps.
- `roster/fav_button.rs` (new): on touch, a Favorite pill in the card thumbnail's top-right corner. Gold star once a favorite, outlined while not; the word "Favorite" beside it where the thumbnail is wide enough, else star only. Tap = △. Not in the lobby (△ is Handicap there).
- `roster/band.rs`: Rename pill taps (keyboard/touch seat = N). Leave pill taps on the keyboard seat (= Esc/○); a controller's seat leaves by its own ○. Also fixes a crash in the band's name fitting with an empty name list.
- `roster/card.rs`, `confirm.rs`: the compact card (Ready to play?) shows this machine's Rename pill and keeps its tap over the card's own tap.
- `online/pill_lift.rs` (new), `lobby.rs`: the lobby's own card keeps its Costume ◀ ▶, Hand and Leave pills tappable over the whole-card tap.
- `daily_challenge/draw.rs`: the name line ("Set your name…" / "Playing as … - change name") also sits at the foot of the Match conditions panel, so Change name is tappable from any tier, not just the Leaderboard.
- `tour_screen.rs`: the setup list's per-name remove x was under the row's tap; now drawn on top.

Already tappable before (the test confirms): Singles/Doubles, Stock/Modded and Refresh (Daily), Open to online (Challenge, Gauntlet), Handicap and Rules, Change character, Add CPU, Remove (Assign, roster), Reset to defaults (Controls), Hear voice (umpire), Delete (Continue), Settings pill.

## Checks

- `tools/check.sh -p hst`: passed (all tests).
- `HST_TOUCH=1 --shot` of roster, Ready to play?, lobby, Daily and Tournament setup at 852x393, and roster at 1024x768, in `context/f135a/run1/` (git-ignored, not in git).

## Not verified / not 1:1

- Front-end is ours to design (PLAN.md), so nothing was compared against the original.
- Back (○) is left out of the check: F135 (the header Back button that replaces the face buttons) hasn't landed.
- Emote (keys 1–4 / right stick) is not checked: no tap target was asked for.
- In the lobby (`Screen::Lobby`) the band's Rename pill stays untappable: there Start/N starts the match for the host, so the pill has no pad action of its own to mirror. Renaming works on the select.
- The Favorite pill shows star-only on phone-size cards (thumbnail too narrow for the word). Checked by eye in shots only.
- Clubhouse has no player card any more (F53), so its Rename/Leave mean the same select band.

Review: fixed — a controller seat's Leave pill no longer sends a Drop (that is the host's Remove); the Ready to play? screen lifts only the Rename taps inside its cards. Act::Select (Assign's Put down) and Emote stay outside the check: Assign's cards take a tap for Select already (tap picks up / puts down).

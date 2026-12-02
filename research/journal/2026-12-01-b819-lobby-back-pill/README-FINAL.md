# B819 — The lobby screens' back pill

User, 2026-12-01, with a video: on the character select, Ready to play? and the Online lobby, the back control was a
bare "<" at a fixed spot over the title ("R<dy to play?", "C<ose your player"). In the Online lobby it sat on the
"Connecting to the relay" banner and did nothing when clicked: its spot had no hit, and the title's Back hit was
below the banner.

## What changed

- `crates/hst/src/play/main_menu/frame.rs`: new `frame::back_pill` and `frame::back_and_title`. The back control is
  a yellow "< Back" pill in the look of the Main Menu's "< Title Screen" pill (same colours, rim, "<" and word
  proportions), at the top bar's left, under the relay's banner. It has its own Back hit. The title follows it and
  shrinks (to half at most) where it would reach the top bar's buttons (Online lobby: Copy link / Public / code pill,
  `Menu::lobby_title_right` in `online.rs`).
- `roster.rs` calls the pill. `main_menu.rs` no longer draws the old title arrow on the select, Ready to play? or
  Online lobby. Mode and Assign keep theirs.
- The pill is drawn on the page, so it slides with the page as the Main Menu's pill does. A press on it is the same
  Back as ○/Esc: mouse, touch and pad all go through the same Back press (pointer taps send it as 1P's device).
- Ready to play? already shares the select/lobby's frame, buttons, fonts and colours (same roster screen). The picked
  Sets/Games cell's ‹ › match the strip's other arrow cells, so only the back arrow changed.

## Checks

- hst `the_back_pill_backs_out_of_the_online_lobby` (`online.rs`): at 4:3, 16:9, 21:9 and 9:16, on the lobby and its
  select, the pill is under the band and clear of the top bar's buttons. Tapping it steps out of the lobby: the pick
  is undone first, then the leave prompt when others are there, and straight out when alone.
- `main_menu` tests pass.
- Shots: `context/b819/before/` and `context/b819/after/` (lobby-relay, chars-relay, chars2, confirm-handicap at
  16:9 and 4:3, chars2 at 9:16).

## Not verified / not 1:1

- The pill says "Back" rather than naming where Back leads (as "Title Screen" does). Back on these screens is stepwise
  (unready a pick, leave a seat, then leave) and has no single destination.
- The Main Menu pill has no press animation of its own beyond the page slide. "Same press/slide animation" here
  therefore means the pill slides with the page and Back plays the usual back slide. No separate press effect added.
- Menus are ours: there is no original to compare against.

## Review

- Fixed: the title words were still a second Back target beside the pill; now the pill is the only one. New test
  `the_back_pill_on_ready_to_play_goes_back` (online.rs) taps the pill on the local Ready to play? at 4:3 and 16:9.
- Pad: the pill is a pointer target; a pad's Back stays ○, unchanged.
- Not changed: the online confirm screen's own bottom "< Back" button (`confirm::draw`, online path). The Online lobby
  is the select now (M121), and Back on that screen's confirm returns to the lobby. At 4:3 the Ready to play? strip
  cuts "Random Court" / "Random" short, as it did before this task (B818's before shots show the same).

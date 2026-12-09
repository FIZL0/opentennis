# F81: L3 / Mode button opens the Mode menu (concept K18's approved option)

What changed for the player:
- On the local Match roster (character select), 1P's L3 (keyboard: M), or a tap/click on the roster's
  Singles/Doubles pill (now the Mode button, showing the L3 glyph), opens the same Mode menu the online lobby
  uses: Match Singles/Doubles, Tournament Singles/Doubles, Team up Gauntlet/Challenge/Daily challenge, Cancel.
  A dot marks the current mode. Help line: "The dot is the mode now. Your players come along."
- Match Singles/Doubles swaps the format with picks following their seats. Another mode opens its setup page
  with the seats kept (Tournament applies the picked format only when no cup is saved). ○, Cancel or a press
  off the box leaves the roster as it was. While the menu is up, other devices' presses are ignored.
- △ stays Favorite on the roster; □ stays Remove everywhere.
- Online: the host's Mode moved from △ (lobby) and □ (online select) to L3 on both. The lobby's top-bar Mode
  pill shows L3, and a tap still opens it. A guest's △ still swaps team. A quick match still looking keeps □
  for its flip.
- The legend lists "L3 Mode" (keyboard M) where it applies.

Code:
- New crates/hst/src/play/main_menu/mode_local.rs (+ mode_local_tests.rs), reusing
  online/mode_menu.rs (draw_menu_help with its own help line).
- Press gains `mode`.
- hst-play legend gains Act::Mode with glyph slot MODE_GLYPH = 8 (PAGE_GLYPHS 9).

Tests:
- mode_local_tests: L3 opens on the mode now; nothing changes until a pick; ○/Cancel; Match Doubles swap;
  Gauntlet/Challenge/Tournament with seats kept; only 1P, and only on a Match roster; △ stays Favorite;
  the Mode button tap; legend; online L3 on lobby and select; host's △ no longer opens; fits any aspect
  incl. phones.
- Existing online tests moved from △/□ to L3; the pointer test now taps the roster's Mode button.
- `tools/check.sh -p hst`: 765 passed. `-p hst-play`: 344 passed.

## Not verified / not 1:1

- No comparison with the original: the front-end is ours to design (PLAN.md), and the original has no such menu.
- Not looked at on screen (no --shot taken). The layout is checked only by the aspect-ratio hit-rect test.
- "Players kept" means seats/devices kept. Names typed on the roster are not carried into the Tournament entry,
  and Gauntlet keeps its own format logic.
- L3 on real pads is untested by hand (stick clicks can be stiff). Keyboard M was chosen because it was free
  in the default bindings.

# B937: online lobby top bar on a small window

On a small window the room code pill in the online lobby's top bar was crushed: the "Online, joinable" status chip
drew over it, so only one letter of the code showed (between Public and Doubles). Now the code shows whole and the
status chip gives way first.

- Reproduced: yes. Before shot at 800x600 (`HST_MENU=lobby`, `tools/shot.sh`) showed only "C" of the pill before
  the status chip. Kept in `context/b937/before-800.png` (not in git).
- Cause: the code pill's place is clamped to a minimum width. The pill kept its caption (CODE) and the full status
  chip, and gave the code whatever was left, about one pixel, so the code text was squeezed away.
- Fix (`crates/hst/src/play/main_menu/online/draw.rs`): the corner pill now fits in steps. Caption + status words +
  padlock, then drop the caption, then shrink the status chip to its coloured dot, then drop the padlock (the dot's
  colour says the same), then drop the chip. Only after that would the code squeeze. A new layout function returns
  the pill's rect, the code's span and the chip's form, and the drawing uses it. The tournament screen's corner pill
  uses the same function; it is wide there, so it does not change.
- Test: `crates/hst/src/play/main_menu/online/corner_tests.rs`. At 4:3, 5:4, 16:10 and 16:9 at Menu Size 1; phone
  sideways at 19.5:9 and 16:9 and upright at 9:16 at 1.3; and 4:3 at 1.5. Host and guest, joinable or not: the code
  pill does not overlap Copy link, Public or Singles/Doubles, the code gets its full width, and the status chip sits
  right of it inside the pill and is never dropped. A second test checks that a 21:9 view keeps the caption and the
  status words.
- After shots: `context/b937/after-800x600.png`, `after-844x390.png`, `after-390x844.png`. At 800x600 and the upright
  phone: Copy link, Public, "K7QX" with a green dot, Doubles. The 844x390 sideways phone keeps "CODE K7QX Online,
  joinable" in full.

## Not verified / not 1:1

- The lobby's top bar is our own design (front-end, not in the original), so there is nothing to match.
- On narrow views the status shows as a coloured dot only, without its words. While friends can't join, the notice
  band under the bar still says why in words.
- The tests use a fixed-width test font, not the real one; the real font was checked by the screenshots only.
- Not checked on a real phone, only at phone window sizes on the desktop.
- The code's place in the bar never gets narrower than its minimum width, which holds a 4-letter room code with its
  dot at every view tested. A guest's long lobby name, or "Ready to share", could still squeeze there, as the last
  step.

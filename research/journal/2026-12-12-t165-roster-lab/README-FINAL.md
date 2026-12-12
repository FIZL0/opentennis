# T165 Roster lab

Goal: run the real character select in agent-lab (github.com/FIZL0/agent-lab) with no disc, so a person can try
changes in the browser. Placeholders show names. Four problems to try:

1. The Confirm button is not clear.
2. Computer players (COMs) can't be selected.
3. You can't change your own character while a COM is changing.
4. The roster preview shows before any player is clicked.

## What was built

- `crates/hst/src/play/main_menu/roster/lab.rs`: `RosterLab`, exported to the browser build with wasm-bindgen.
  It holds the game's own Menu state on the character select, with 1P seated on the keyboard. It draws with the
  game's own `drawn` layout. Each quad goes to page pixels the way the game places it (widescreen place and
  vplace_in). Taps go to the game's own hit test (`tap_area::tap_at` for touch, `hit_at` for the mouse), then to
  `Menu::point`.
- Keys follow the game's keyboard: arrows, Enter, Space and J for ✕; Esc, Backspace and K for ○; L for △; Z and X
  for costume; Q and E for sections; plus Tab, N, C and M.
- Faces, the 3D preview and other disc art become placeholder cards that show the character's name.
- Letters come from our own baked font sheet (`letters-k2.bin`), so nothing from the disc is needed.
- Without a disc the text tables are placeholders: every grade is C, the style is all-round, Carol and Will are
  left-handed, and there are no COM ranks.
- `hits()` lists the tap areas with the game's act names. Checks and the lab chat's agent use it.
- Tests: `roster/lab_tests.rs`, four tests. They cover drawing without a disc at phone, upright and wide sizes; a
  phone tap then Confirm picks a character; keyboard 1P, Add CPU, then a COM pick; and hits under the cards.
- Page `web/lab/index.html`: a canvas renderer for the frame, a bar with Touch, Doubles and Start over, and a status
  line that shows each slot's pick, with ✓ when ready. It defines `window.hstTouched` (the game's page asks it
  whether it is played by touch) and `window.roster` (for the lab agent).
- Adapter `tools/lab/adapter.py` (with `example.json`). It serves `/pkg/hst.js` and `/pkg/hst_bg.wasm` from
  `web/pkg`, `/letters.png` (first level of `letters-k2.bin`), `/font.ttf` (our OFL font) and `/lab-config`
  (example data). `watch()` includes the wasm build, so a rebuild reloads the page. `chat_brief` and `chat_paths`
  let the lab chat's agent edit roster code and run `tools/lab/build.sh`.
- `tools/lab/build.sh`: the WebGL2 release browser build into `web/pkg`, without wasm-opt. `tools/web.sh` also works.
  From cold in a fresh target-wasm it takes about 15 minutes. The unoptimised wasm is about 170 MB.

## How to run it

1. In the opentennis checkout, run `tools/lab/build.sh` once (or `tools/web.sh`).
2. Clone https://github.com/FIZL0/agent-lab somewhere and `cd` into it.
3. Run `python3 -m lab --adapter <opentennis>/tools/lab`. Add `--chat` for the chat whose agent edits the roster
   live.
4. Open the printed URL: `http://127.0.0.1:8790/lab?t=lab`, or port 8791 with `--chat`.
5. Pick phone, tablet or wide at the top. Tick Touch to play as a phone: tap a face, then Confirm.

## Checked

- The lab started and the page loaded in headless chromium at 390×844 (phone upright), 844×390 (phone on its side)
  and 1280×800 (wide).
- Phone: tapping Cody shows him. Confirm (bottom of the card) picks him, and the status reads "1P: Cody ✓".
- Wide: clicking Cody picks him. Enter adds a computer player on the open card. Clicking Kent picks the COM, and the
  status reads "COM: Kent ✓", then the Confirm screen shows.
- Screenshots are in `context/T165/` (git-ignored, not in the journal).
- For the four problems, the shots show: on the phone the Confirm button is a small red pill at the card's bottom
  right. The open 2P card says "Tap to add CPU" when upright.

## Found while checking

On a phone (Touch on), after a tap on the open card adds a computer player, a tap on a face in the computer's own
grid lands on its cell but doesn't change its pick; with the mouse on the wide page the same click picks it. That is
the "COMs can't be selected" problem, and the lab shows it. It is left for the person to fix in the lab; the test
`a_com_picks_by_tap_on_a_phone` stops at the computer joining and its grid being under the finger.

## Not verified, not 1:1

- Placeholder cards replace faces, the 3D preview and disc art. This is by design, since there is no disc.
- Grades, styles and COM ranks are placeholders. They come from the disc.
- The select's slide animations and timed text scrolling do not run. The page redraws on input only.
- Controller (pad) input is not in the lab. Only keyboard, mouse and touch.
- On a phone in landscape, the touch pad's zones are laid out the way the game's tests lay out a phone. There are no
  safe-area insets.
- The agent-lab chat (`--chat`) was not driven end to end. Only the plain lab was run.

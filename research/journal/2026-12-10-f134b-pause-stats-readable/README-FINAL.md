# F134b: pause screen stats board readable on phones

From the user's phone shot (`context/notes/uploads/20261210-102605-IMG_2934.PNG`). The '1P' and 'COM' tags and the player names in the stats header were tiny. The stat numbers were not centred in their columns, and the player names on the top score panel sat left of their portraits.

## Root cause

Low-memory devices (phones, `textures::low_memory`, forced on desktop with `HST_LOW_MEMORY=1`) get `menu_art::art_k()` = 2, not 4. `name_tags.rs` and `name_tags/fit.rs` allocated their word pictures at the constant `menu_art::K` (4), but `menu_art::stamp` drew the letters at `art_k()` (2). Every word picture came out half size in the picture's top-left corner. That covers the header names, the 1P/COM tags, "Stats", "Match Rating", the score board names and the in-match head tags. It is also why the score board names were left of the portraits.

Reproduced on desktop with `HST_LOW_MEMORY=1`. `context/f134b/run1/lowmem_wide.png` matches the upload.

Fix: the pictures are allocated at `art_k()` too.

## What changed

- **Header tag.** The 1P/COM tag is 20 px tall (was 19, shrunk into a 42-px room). It is white, not the pill colour (pink on pink did not read). It sits centred in the room beside the face. That room now runs from past the ring to the column's inner end (`cells::tag_room`): 144 px in singles, 47 in doubles.
- **Rank label.** "Lv 5" and the tier names use 10-px capitals (was about 6.6). They are centred under the tag (`cells::rank_label` replaces `cells::rank`).
- **Header ribbon names.** Line height 20 (was 16). Singles names fit the 186-px room; doubles, 90.
- **Stat values.** Values and their units are centred in their cells (`values::centre`). This replaces the single right edge from F115. `values::value` and `UNIT_COL` are removed.

## Checked

- `tools/check.sh -p hst-play match_stats`: 38 passed.
- `tools/check.sh -p hst-play name_tags`: 10 passed.
- Shots are in `context/f134b/`. `run1` is before (normal and low-memory). `run3` is after: singles at 19.5:9 (1560×720, touch) and 16:9 (1280×720), each with `HST_LOW_MEMORY` 0 and 1, and doubles at 19.5:9 low-memory.
- Shot command: `env -u HST_BG HST_WEATHER=0 HST_PAUSE=5 HST_TOUCH=1 HST_SIZE='1560 720' tools/shot.sh OUT --play --singles --shot-at 9`.

## Not verified / not 1:1

- Not run on a real phone. The phone's low-memory path was reproduced on desktop with `HST_LOW_MEMORY=1`.
- No unit test covers the scale mismatch. `art_k()` reads the environment and device, and tests cannot switch it safely in parallel.
- The pause board is our own front-end design, not 1:1 with the original (PLAN: menus don't have to match). Sizes were set by eye in shots.
- The end screen's board uses the same code and was not shot again.
- Mod characters with long names (the upload's Tbone and Carly) were not shot. A long name wraps or shrinks as before (`name_tags::fit`).

# F77: Online menus (concept K17, option A)

Date: 2026-12-04. State: FINAL.

## Why

User note 2026-12-04: build option A of concept K17 as drawn on the page: an L1 toggle button, one shared match card
for Find a lobby, Continue and Join by code. Exception: the Clubhouse's Continue tile stays a plain tile with no match
card in it.

## What changed

Code is in `crates/hst/src/play/main_menu/` and `crates/hst-base/src/net.rs`.

- The Just me / Friends here / Online switch is gone. An "Online off / Online on" toggle pill sits at the top left
  (`clubhouse/switch.rs`). L1/R1 flips it on a pad, Q/E on keys. Tab no longer flips it (on the code page Tab still
  means Delete). The legend says "Online on/off".
- Main menu tiles (`clubhouse/tiles.rs`, `clubhouse/layout.rs`): Match, Tournament, Challenge, Gauntlet, Daily,
  Continue (a plain tile, "N saved games to pick up"), Find a lobby, Join by code. At 4:3 with a big Menu Size and two
  tile rows, the 3-column layout now starts at 30 view units of spare room (was 44), so the tiles keep growing with
  Menu Size.
- New `match_card.rs`: one card drawn the same way everywhere. A header in the mode's colour with the title and a chip
  (Ready / 3 open / why it can't resume). Below it the court's photo, with each side's faces in a column at its end and
  a score or kind between them, and two fact boxes. Builders: `of_save`, `of_rematch`, `of_cup`, `of_listing` (a
  lobby), `of_code` (a code not in the list). A saved match's card shows the pause menu's score board (faces, 1P/COM
  tags, name pills, set and point counts) over the court photo instead of the face columns, as the old save cards did.
- Continue screen, cup and rematch cards use the match card (`continue_screen.rs`, `continue_cup.rs`,
  `continue_rematch.rs`).
- Find a lobby (`online/find_page.rs`): a sub-page of lobbies as match cards. Left/right moves too; the legend says
  "Move".
- Join by code (`online/code_page.rs`) replaces the keyboard popup. It has a title tab and a Back pill, four big letter
  boxes, and a key grid with Paste / Delete / Clear / Join. Once 4 letters are in, the game looks the code up once. The
  new net command `Peek` (`crates/hst-base/src/net.rs`) is a DHT lookup that does not join; it has a 15 s timeout and
  answers `Peeked` with the host's id or nothing. The right side then shows "Found it" with the lobby's match card, or a
  placeholder (a spinner while looking, "no lobby" otherwise), and a big yellow Join button. On narrow views with no
  room at the side, the found card takes the letter keys' place. The page is sized in view units so it grows with Menu
  Size, and fits every aspect (test `the_page_fits_each_aspect`).
- The session code is kept after leaving a lobby: F74 already made one code per game session, reused by every lobby hosted until the game quits. F77 changes nothing that drops it, so no new code was needed for this part.
- Sample screens for shots (`HST_MENU=`): `main`, `code`, `code-found`, `code-none`, `lobbies-more`,
  `continue-screen-five`.

## Tests

- `tools/check.sh -p hst main_menu`: 607 passed.
- `hst-base` net: 67 passed.
- `hst` online: 120 passed.
- `cargo clippy -p hst -p hst-base --all-targets -D warnings`: clean.

Screenshots at 16:9 were checked by eye: main menu, Join by code with a found lobby, Continue screen with five saves.
Files are in `context/f77/run1/` (git-ignored, not in the journal).

## Not verified / not 1:1

- Screenshots only at 16:9 (main, code-found, continue-screen-five, lobbies-more). Other aspects are checked only by
  tests.
- Not tested live online. No real host was looked up by code. Peek is covered by a unit test and the sample screens
  only.
- Q replaces Tab as the keyboard flip key.
- The code page has a title tab plus a Back pill, which may differ from the concept's drawing.
- No live lobby count on the Find tile. No faces, ping or mods on lobby cards (M203).
- Umpire, length and mods are not in the lobby card's fact boxes.
- Friends here (local co-op) can't be reached now, since the switch is gone (M201).
- The cup card's photo uses the menu's current court, not the cup's.
- Join by code's lookup only works when online is already running (M202).
- On narrow views the found card replaces the letter keys.

## Follow-ups

- M201: a way into Friends-here co-op without the switch.
- M202: Peek should start the network when it is off.
- M203: live count on the Find tile; faces, ping and mods on lobby cards.

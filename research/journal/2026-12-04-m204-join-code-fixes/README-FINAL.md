# M204 Join by code fixes (follow-up of F77's review)

Date: 2026-12-04. State: FINAL.

## What changed

- Narrow views (phone 9:19.5, 4:3 at Menu Size 1.5): when the found lobby's card takes the letter keys' place, the pad
  cursor walks only the wide keys (Paste, Delete, Clear, Join). Up and down go nowhere, a cursor left on a letter key
  snaps back to the wide row, and no letter can be typed on a hidden key (`code_page::keys_step`, used by the Code
  page's key step in `online.rs`). The hand always shows.
- Touch (mobile keyboard mode, wide keys right under the code boxes): the card now sits under the wide keys instead of
  over Paste, Delete and Clear (`code_page::card_room`).
- Network (`crates/hst-base/src/net.rs`): a Peek keeps waiting through Name, Courts and Seat sent meanwhile. Cut short
  by any other command, it still answers with the new `Event::PeekFailed(code, PEEK_CUT)`, and the page asks again while
  that code is still typed. A lookup error (DHT unreachable, timeout) answers `Event::PeekFailed(code, why)` instead of
  `Peeked(None)`. A stale record still counts as no lobby.
- The page shows "Couldn't look the code up" with the reason on the card, and "Couldn't look the code up (why): check
  your connection. Join still tries." in the hint line. A network that fails to start (can't bind or reach the DHT)
  answers every lookup already asked with `PeekFailed` and its reason, so the spinner ends that way too; other
  failures (a join's) don't touch the lookup.

## Tests

- `code_page::a_found_card_keeps_the_cursor_on_the_wide_keys`: 9:19.5 and 4:3 at Menu Size 1.5. Walks the cursor,
  checks the drawn hits, and compares card room with the wide keys for both the pad and touch layouts.
- `code_page::a_failed_lookup_says_so_and_a_cut_one_is_asked_again`
- `net::a_cut_peek_still_answers`
- `net::a_failed_peek_says_why`

## Not verified / not 1:1

- Front-end only (menus are ours, not the original's): nothing to compare against the original game.
- The touch layout was checked by geometry in a test, not on a phone. The test build can't switch mobile keyboard mode
  on: it is fixed per process by `HST_TOUCH` or the platform.
- `a_cut_peek_still_answers` passes either way if the DHT lookup itself answers before the cut lands (offline it can
  return at once). The cut path is covered by its structure, not forced.
- After a failed lookup, retyping the same code doesn't look it up again: the page keeps the failure for that code.
  Join still tries the code.

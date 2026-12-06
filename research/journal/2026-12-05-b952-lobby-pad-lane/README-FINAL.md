# B952 — online lobby on a phone on its side, laid out around the touch pad

## Report

The user's iPhone screenshot showed the online lobby with the touch controls on, phone on its side: the stick over
card 1 and the Court cell, the face buttons over the 4P card, shoulder buttons over the title tab, and blank
shoulder buttons. The lobby now does what the Clubhouse (B924) does: its cards, settings strip and Start sit in
the **pad lane** between the stick and the face buttons; the header band starts under the shoulder row; a shoulder
button with no word on that page is off the pad.

Reproduced: yes. On main (`HST_TOUCH=1 HST_SIZE='852 393'`, `HST_SAFE=59,0,59,21` and the screenshot's
`0,59,0,34`, `HST_MENU=lobby` / `lobby-hosting`): shoulder button over the title tab, stick over card 1 and Court,
face buttons over 4P, four blank shoulder buttons on the hosting page. Before/after shots: `context/b952/before/`
and `context/b952/after/` (lobby-notch, lobby-user, hosting-notch; after also mode-notch, chars-relay-notch,
lobby-1280).

## What changed

- `touch_pad.rs`: `pad_zones` / `zones` give the shoulder row, face-button and stick boxes; a blank shoulder button
  is hidden on menus (not drawn, not hit). In a match only □ hides, as before.
- `safe_reach.rs`: `Reach` carries the face and stick boxes in menu units (`with_pad`).
- `lobby.rs` / `menu_impl.rs`: `lobby_sides` clamps the lobby's columns, strip and Start to the lane on a
  touch screen on its side. `pad_drop` drops the title band with the top bar under the shoulder row; `title_bar.rs`
  draws the dropped band (`dropped`), filling up to the window top behind the shoulder row.
- `pad_lane.rs` (new): on the online lobby/select with a lane, the Menu Size steps down by 0.05 (floor 0.6) until
  the lane is ≥ 600 units and the cards keep their least height (`columns().whole`).
- Tests: `pad_lane_tests.rs` — six phone/16:9 sizes with and without safe insets, Menu Size 1.0–1.25, host and
  guest: every card, strip cell, Start and top-bar pill is on the window, below the shoulder row, clear of the face
  buttons and the stick; checked to fail with the lane clamp turned off. `touch_pad_blank_tests.rs` for the
  hidden blanks.

## Decisions

- Shrink rather than squeeze: squeezing the cards into a phone's lane at full size dropped the foot to four rows
  and overflowed card 1, so the page gets a smaller Menu Size in the lane instead.
- Blank shoulder buttons hide only on menus; in a match they stay where the thumb expects them.

## Not verified / not 1:1

- No real phone: shots are desktop `--shot` runs with `HST_TOUCH`/`HST_SAFE`.
- The web build's own pad (`web/touch.js`) is separate and still shows blank buttons.
- The relay "Connecting…" ticker on the hosting page spans the full width and can sit under the stick's top.
- The Clubhouse zoom into the lobby ends where the undropped tab would be, then snaps down by the drop.
- The screenshot's insets (top 59, bottom 34, sides 0) look like portrait insets on a phone on its side — maybe a
  separate safe-area bug; not touched.
- Text is smaller on phones (Menu Size down to 0.6).
- Front end: no original to match.

## Review

- Two labels on R1 ("Swap team" + "Costume"): the "Swap team" was the lobby's Mode pill under the R1 button, not a
  second button label. B936b had already dropped the top bar; now the band drops with it, and the layout test
  asserts every pill is below the shoulder row. The user's phone ran v2.0.1, which came before B936b.
- "Back" clipped: the pad buttons are now tested to sit wholly on the window (`pad_buttons_on_screen`). The words'
  own width is not measured; the after shots show "Back" whole.
- Hiding blank shoulder buttons applies to every menu. A menu action on L1/R1/Select/Start with no legend word for the
  touch player can no longer be pressed by touch. That is intended: a button without a word was a guess.
- `pad_lane::scale` rebuilds the grid up to ~9 times in `fit_grid`, and only on the online lobby/select with a pad.
  This cost was not measured on a phone.

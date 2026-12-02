# B814: 3D character previews broken everywhere

User report: the select 1P box and the Challenge opponent box were empty, Carol floated over the home's Daily tile
while Challenge opened, and Challenge's conditions panel did not follow the highlighted row.

## Cause

- Empty boxes: since F53/F56, a page opened from a home tile (and the select, confirm and lobby after it) shows a
  who's-playing chip ("Just me") on its title band, and B813 relabels the tab. `render.rs` draws the page inside
  `title_bar::labelled` and `title_bar::chipped`, but `previews.rs` laid the page out bare to find each preview quad.
  The chip adds quads before the card, so the live model's UI node got a lower ZIndex than the card box's fill as
  drawn on screen: the model rendered but sat under the light-blue fill. Directly opened pages (HST_MENU shots, the
  list-style menu) had no chip, which is why they looked fine. The still picture shown before the live model loads
  also looked fine, so the shot timing hid the fault.
- Carol over Daily: during the zoom out of a tile, `previews.rs` took `slide.leaving()` (the zoom frame up to its last
  preview quad) as the home's player card. That frame also holds the coming page's card, so the opponent box's quad
  was shown with the home player-card character (Carol). The home has had no player card since F53 (`card_shown` is
  always false).
- After that, the coming page's card followed the page's overall incoming shift, while the zoom slides each panel in
  later and staggered, so the card floated over the home tiles before its panel arrived.
- Panel vs row: a pointer hovering a list row moved only the cursor row; the highlighted match (`challenge.at`)
  changed only on key presses.

## Fix

- `previews.rs` `shown_layout`: lays the page out with the same label and chip as `render.rs`. Used for the select,
  confirm, lobby and assign cards, and the Challenge and Gauntlet cards.
- `previews.rs`: the leaving-home path runs only while the home draws a card. During a zoom that opens a page, cards
  take their place, and their draw order comes from the zoom's own frame (new `Slide::zoom_cards` in `slide.rs`). A
  card is shown once its panel is at least half faded in (`zoomed_cards`).
- `challenge_screen.rs` `challenge_follow_row` (run every frame from `challenge_frame`): the list page's highlighted
  match follows the highlighted row. A team-up guest's match comes from the host.
- Tests: `a_card_takes_its_boxs_draw_order_under_the_title_chip` (previews) and
  `challenge_screen_panel_follows_a_hovered_row`.

## Checked

Shots are in `context/b814/` (scratch, not committed).

- Home to Challenge with the zoom slowed 8x (`HST_SLIDE_SLOW=8`), at 1280x720 and 960x720: no model on the home at
  any frame. The opponent card comes in with its panel and fills its box. After the zoom, Ashley shows; moving to
  No. 2 shows Jun, with the panel following.
- Character select via Match, Singles, cursor moved onto Cody: the 1P box shows Cody, at 16:9 and 4:3.

## Not verified / not 1:1

- Gauntlet's and the team-up lobby's cards were not shot with a card up. Gauntlet's setup page shows none, and a
  team-up lobby needs a second player online. Both take the same fixed path (`shown_layout`) as Challenge and the
  select.
- Pointer hover on the Challenge list is covered by the unit test, not by a live shot (shots read no mouse).
- Menus are ours to design, so there is nothing to match against the original here.

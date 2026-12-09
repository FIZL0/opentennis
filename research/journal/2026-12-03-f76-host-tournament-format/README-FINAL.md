# F76: hosting a tournament asks Singles or Doubles

Task: the Clubhouse's Tournament tile and the list menu's Host Tournament row used to open a singles cup with no
question asked. Doubles was only reachable through the lobby's Team up menu. Now both ways in ask Singles or Doubles
first, the same way the lobby's Tournament mode button does since F73.

## What changed

The lobby opens as before, straight onto the cup's Who's playing? page (B825). The F73 Tournament menu (Singles,
Doubles, Back) is shown over that page, with Singles highlighted. The asking happens there rather than on the
Clubhouse or list screen before it, so both ways in share one menu and one place to draw and step it. Back then
gets the page's own leave behaviour: it asks first if others are already in the lobby, and if the host cancels that
leave, the menu comes back.

Choosing Doubles turns the page into a doubles cup's page. A typed name joins the host's team, and a friend on their
own machine gets a computer partner. It also sets the cup's format, so the cup plays doubles. Choosing Singles keeps
the page singles. While the menu is up, the arrow keys and the pointer move the menu, not the page, and typing is
switched off. The legend reads Move / Choose / Back.

The code is in `crates/hst/src/play/main_menu/online/cup_format.rs` (`cup_format_page_open`,
`cup_format_page_step`, `draw_page`), with a `format_page` row on the Team state in `online/team.rs`. The hook is in
`club_online` in `online.rs`, and the press routing is in `cup_step` in `online/cup.rs`. The cursor, legend and typing
guard are in `tour.rs`. Tests: `tile_asks_singles_or_doubles` in `online/cup.rs` covers the tile, `host_from_tile` now
picks Singles, and the hosts tests check that the list menu's Host Tournament row opens the menu.
`tools/check.sh -p hst main_menu` passes, 934 tests.

## Not verified / not 1:1

The front-end menu has no original equivalent, since the original game has no online play. It has not been tested
live in the running build. Only the unit tests and a draw at 4:3 and at a wide aspect ratio have been run.

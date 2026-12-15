# F132: monochrome UI icons across the deeper menus

Task: use the monochrome UI icons from `ui_icons.rs` (`Tex::UiIcons`) in the deeper menus (settings, online lobby, character select, umpire picker).

## What landed

- **Icon atlas:** `crates/hst/src/play/main_menu/ui_icons.rs` gains two icons: Lock (padlock) and Globe (rim, meridian and two parallels).
- **Icon label:** new `Draw::icon_label` draws an icon and its words centred as one unit on a pill. The words squeeze when space runs short; the icon keeps its size. Helpers `icon_side` and `icon_room` size the two parts. Test: `a_pills_icon_stays_inside_it`.
- **Settings pill** (`settings_pill.rs`): a gear sits before "Settings", and the pill's width counts the icon. The lobby's fixed width went from 84 to 100 mockup px, so the code pill gives way first, as before.
- **Online lobby top bar** (`online/lobby.rs`, `top_bar`):
  - Copy link wears the link icon.
  - The host's Public/Private button wears a globe while Public and a lock while Private.
  - A LAN host's Paste wears the link icon.
- **Character select:**
  - The costume pill's hand-drawn quad shirt is gone (`shirt` removed from `main_menu.rs`). It is now the atlas Costume shirt in the seat's colour (`roster/pills.rs`).
  - The favourite badge on tiles is the atlas star in gold over a dark rim (new `fav_star` in `roster.rs`). `tabs::star`, which drew the font's `*`, is removed.
- **Umpire picker:** a white speaker icon sits left of the "Hear voice" pill in the header.

## Tests

- `tools/check.sh -p hst main_menu`: 821 tests pass, including the settings pill and lobby tests.

## Verified

- By eye, with `HST_MENU` screenshots of the lobby (with `HST_TOUCH=1`), lobby-guest, roster2-favs and umpires. They are in `context/f132/`, not committed. They were compared with the concept `context/ui-icon-concepts/07-menu-monochrome-icons.jpg`.

## Not verified / not 1:1

- These menus are ours to design (PLAN.md). The original game has no such icons, so this was checked only against the concept, by eye.
- Private's lock icon in the top bar was not seen on screen: no `HST_MENU` state shows a private lobby. It is covered only by the atlas test.
- The relay status chip ("Online, joinable") keeps its coloured dot instead of the Online (Wi-Fi) icon. The dot's colour carries the status. Read the brief's "Online/Settings" as the Settings pill.
- The Favorites section heading's star (`tabs.rs` heading) is unchanged.
- "Copy long code" squeezes slightly in its 104 px button now that the icon takes room.

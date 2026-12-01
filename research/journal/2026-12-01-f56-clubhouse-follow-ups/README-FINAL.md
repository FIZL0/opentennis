# F56 — Clubhouse home follow-ups from F53 review

## Task

Follow-ups from the F53 review (`research/journal/2026-12-01-f53-one-play-menu/README-FINAL.md`): stop stale
ways home after an online page is left, put the who's-playing chip on the deeper mode pages, keep the header
at the foot of the view, and keep the chip from pushing the top-bar pills off narrow views.

## What changed

- **Stale way home** (`crates/hst/src/play/main_menu/clubhouse.rs`, `Menu::club_settle`): run every frame from
  `club_due` before any press. On home it remembers the mode tile it's on (`Club::mode`). It drops `Club::came`
  (the online page's way home) on home, and on any page that isn't an online page (Online, Lobbies, Lobby, Code,
  Mode, Assign, Chars, Confirm, Playing) while no lobby is up (`online()` false). A match launched from a lobby
  and quit to home, or a Gauntlet/Challenge page opened to online afterwards, no longer leaves a stale way home.
- **Lobby Back after F27** (`crates/hst/src/play/main_menu/clubhouse/online.rs`, `back_to_online`): a lobby opened
  to online (`net.team.open` set) clears `came` first, so its Back returns to the Gauntlet or Challenge page.
- **Chip on deeper pages** (`Menu::page_chip`, clubhouse.rs; used by render.rs instead of `clubhouse::chip`): the
  first page's label still gives the chip. Deeper pages (Mode, Assign, Chars, Confirm, Online, Lobbies, Lobby,
  Tournament, Gauntlet, Challenge) show it while `Club::mode` is set. It reads "Online" while a lobby is up. None
  on home, Settings, Mods, Extras, or on pages opened from a pill.
- **Chip on title-only pages** (`Draw::title_chip`, `title_bar.rs`): on pages whose title is plain words (the
  select's "Choose your player" and "Ready to play?" in roster.rs, the online confirm in confirm.rs) the chip sits
  right of the title. It is drawn only where it ends before the next top-bar pill (mode pill or code pill), so it
  never pushes or overlaps one on a narrow view.
- **Header at the foot** (`clubhouse/bar.rs`, `header` and `header_rows`): the pads/disc and version lines are placed
  from the view's foot and right edge (`grid.view`) in Centre anchor. They were fixed at y 412/430, pinned to Sides.
  Before, the version line ran into the legend strip on short (1280×400) and portrait (720×1280) windows, and
  touched it on 4:3.

## Checks

- New tests in `crates/hst/src/play/main_menu/clubhouse/tests_settle.rs`: `an_online_way_home_is_dropped_off_online_pages`,
  `an_opened_lobby_goes_back_to_its_page_over_a_stale_way_home`, `deeper_mode_pages_wear_the_chip`,
  `the_header_keeps_to_the_view_foot`.
- `tools/check.sh -p hst main_menu`: 474 passed.
- By eye with `tools/shot.sh`:
  - Select and Ready to play? at 1280×720 and 720×1280: chip right of the title, clear of the Singles pill.
  - Gauntlet and Challenge pages in portrait: chip clear.
  - Home at 1280×400, 720×1280, 1280×720 and 960×720: header above the legend strip.
  - Screenshots are in `context/f56/run2` and `context/f56/run3` (not committed).

## Not verified / not 1:1

- The online select and lobby (title "Online lobby") show no chip. The code pill starts right after the title, so
  there is no room, and `title_chip` isn't called there.
- At Menu Size 1.5 on a 4:3 view with every row up (Continue, Rematch and the online pills), the online pills reach
  about 5 units into the header's room. That is F53's layout at its smallest tiles. The test covers the set-up only
  up to Menu Size 1.25.
- The pause-quit and match-launch paths are covered by unit tests of the settle rule. An online match was not played
  against a live relay.
- This is a front-end screen, so no PCSX2 comparison is needed. PLAN says menus are ours to design.

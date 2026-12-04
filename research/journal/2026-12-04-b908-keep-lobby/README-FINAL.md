# B908: Online keeps your lobby while you visit other menus (2026-12-04)

## Problem
Going Back out of a lobby and then into Match (or the Clubhouse Online entry, or the list menu's Online) dropped the
lobby and searched for a new one. The same lobby should stay open while you visit other menus.

## Reproduced
A new test, `kept_tests::back_home_and_match_again_is_the_same_lobby`, failed before the fix (`context/b908/before.log`,
git-ignored). It passes after, along with the other 4 `kept_tests` and the online suite: 138 tests (`context/b908/after.log`).

## Fix
- Back on a keepable lobby (a plain lobby, before its match; not a cup, a team-up, or a page opened to online) always
  asks "Leave the lobby?" with Leave / Keep open / Cancel. The cursor starts on Keep open.
- Keep open (`crates/hst/src/play/main_menu/online/kept.rs`):
  - Sets the lobby's select state aside (go, seats, players, bots, scroll) and unreadies this machine. If the machine
    was ready, it sends `Prepared(false)`.
  - Goes to the main menu on the tile that opened the lobby. No Leave is sent and the network stays up.
  - The lobby's Room/Lobby events keep updating it while you are away.
- Match (`home.rs` `go_online`), the Clubhouse Online entry and the list menu's Online reopen the kept lobby on its select
  with "Back in your lobby." and no search.
- A match the host starts while you are away launches from the restored select.
- The kept lobby ends on Leave, on Failed (the lobby closed), or when online is quit (Fx::Off or Net gone).
- `Net::set_away` (`crates/hst-base/src/net.rs`): `in_room()` is false while kept, so the lobby chat does not grab keys
  on other menus.
- The `back_pill` test was updated: alone in the lobby, Back now asks, and Leave leaves.

## After a match
The game already returns into the lobby after a match, and the same prompt keeps it from there. The test
`kept_tests::after_a_match_the_lobby_is_kept_too` covers this from the lobby screen. It does not play a real match.

## Glossary
"Kept lobby" is in `GLOSSARY.md`.

## Not verified / not 1:1
- Not checked in the running app. No live two-machine or relay run.
- Not checked: a guest who is away while the host starts a match, and how long the relay holds an idle lobby.
- The after-match flow is unit-tested from the lobby screen only.
- The "Leave the lobby?" prompt and Keep open are our own menu design (PLAN.md), not from the original.

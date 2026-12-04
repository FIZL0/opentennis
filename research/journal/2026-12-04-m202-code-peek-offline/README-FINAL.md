# M202: Join by code lookup when the network is off

Date: 2026-12-04. State: FINAL.

## Why

Join by code only looked the lobby up when online was already running. The menu's poll system sent the lookup
(`Cmd::Peek`) only inside its `if let Some(net)` branch. With no network resource, nothing was marked and the page
stayed on "Looking up" forever, so the match card never showed before Join.

## What changed

- `crates/hst/src/play/main_menu/online/code_page.rs`: new `peek_offline`. It marks the code as being looked up and
  queues `start_or_send` (the B823 helper) with the player's Online settings (menu cfg, or `Online::load`), the court
  mod ids, no rejoin seat, and the `Peek`.
- `crates/hst/src/play/main_menu/online.rs`: poll calls `peek_offline` in an `else` branch when no network runs. This
  is the same pattern as Find a lobby starting the network with `Cmd::Find`. Leaving the page lets the network go the
  same way Find's does.

## Test

- `code_page` `an_offline_lookup_is_queued_once`: the queue is non-empty, the page shows Looking, and no second lookup
  is queued.
- `tools/check.sh -p hst code_page`: 3 passed.

## Not verified / not 1:1

- Not tried live against a real hosted lobby. That needs a second machine or peer hosting with a short code, and this
  was an unattended run.
- Front-end: the original game is a reference only, so there is no 1:1 requirement (menus are ours to design).

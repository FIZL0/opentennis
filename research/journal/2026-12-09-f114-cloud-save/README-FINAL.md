# F114: Cloud save for the account code

With an account code (F113), a player's progress follows the account to a second install. The server only ever sees
an opaque, encrypted blob. Without a code, nothing is uploaded.

## What landed

- `crates/hst-base/src/net/cloud_save.rs` (tests in `net/cloud_save_tests.rs`): one blob per account.
  - The box name is the hex SHA-256 of `hst-cloud/box/1/` followed by the account's ed25519 public key. It is not the
    board ID, so the server cannot link the box to the Daily entries.
  - The contents are JSON `{at, files}`, locked with AES-256-GCM. The key is the SHA-256 of `hst-cloud/key/1/` followed
    by the account's secret key, which only the code produces. Each send uses a random 12-byte nonce.
- Newest wins. Each install keeps `cloud.json` (its box, a digest of its files, and when they last changed).
  - At launch, and after a code is made or entered, it fetches once. A newer cloud copy replaces the local files, and
    the old local files are kept in `cloud-backup.json`. A newer local copy, or an empty cloud, means the local files
    are sent.
  - While the menu is up, the local files are checked every 3 s and sent after a change. Sends are at least 5 s apart.
  - An install that has never synced this account counts its files as older than any cloud copy. Entering a code on a
    new install therefore brings the account's progress.
- What is synced: Challenge progress (`challenge.json`), Gauntlet run and best (`gauntlet.json`), and career stats
  (`career.json`). Not synced: the Daily file, settings, controls or mods.
- Menu side (`crates/hst/src/play/main_menu/cloud_save.rs`): `Menu::profile_due` calls it on each menu frame. A newer
  copy is written, then the cached copies are re-read through `challenge_screen::reread` and `gauntlet::reread`.
  `player_stats::reread` in `crates/hst-play/src/play/player_stats.rs` does the same for career stats. That file was
  outside the task's list; it was needed because career stats are cached there.
- Server (`tools/cloud-save/worker.js`): a Cloudflare Worker with a KV namespace, `hst-cloud-save`. It serves
  `GET` and `PUT /v1/<64 hex>`, caps a blob at 256 KiB, sends CORS `*` for the browser build, and keeps no logs.
  `node test.mjs` in that folder checks it against an in-memory KV.
- Deployed on 2026-12-09 with the wrangler login this machine already has (`~/.claude/ACCESS.md`), at
  `https://hst-cloud-save.ry-ha.workers.dev`. No `HUMAN.md` item was needed. To redeploy, run `npx wrangler deploy` in
  `tools/cloud-save`. `HST_CLOUD_URL` overrides the server; an empty value turns sync off.
- New dependency: `aes-gcm` 0.10. It was already in `Cargo.lock` and does not pull in `getrandom`. The browser build
  checks.

## How it was checked

- Unit tests: lock round trip, a wrong account cannot open a blob, a damaged blob is refused, the box name is stable and
  not linked to the ID, and the newest-wins rules.
- `second_install_gets_the_progress`: two installs against a local stand-in server. Install 1's progress arrives on
  install 2, and install 2's older progress goes to its backup. Install 2's later save arrives on install 1 at the next
  launch. An unchanged, older install sends nothing back.
- `cloud_live_second_install` (ignored) passed against the deployed server on 2026-12-09.
- `node test.mjs` for the Worker passes.

## Not verified / not 1:1

- Not tried in the running game with two real installs (unattended run). The menu's write-and-reread path is not
  covered by tests, which never touch the network or the player's files. The hst-base sync was checked end to end, live.
- Newest wins uses each device's clock. A clock far off can pick the wrong copy.
- Two installs played at once: the last to save overwrites the other. There is no merging.
- Progress saved right before quitting goes up at the next launch, not at once. Sync runs from the menu, every 3 s.
- A Gauntlet run open in the menu when a newer copy arrives could write its own run back on its next save. The copy
  normally arrives at launch, before any run is opened.
- Nothing touches gameplay, so there is nothing to compare with the original game.

# F127 — Account code and cloud save on opentennis.dev Settings & files (concept K30, option B)

The Player panel on the site now has an account row and a cloud save row. The code and the save stay in the
browser. The worker gets a signed wipe route.

## What landed

- `web/index.html`: an `#acct` box in the Player panel, right after the Username row's note. The Hugging Face
  login ("Accounts", `#hf`) stays below it in the same panel, as the approval asked.
- `web/site.js`: a new section, "account code and cloud save".
  - `accountCode()` draws the Account row. With no code it shows Make account and Import code. With a code it
    shows the tag (for example #I8UWE6), the code masked as HST-••••-••••-••••-V4CE, Show/Hide, Copy, and Remove
    with a confirm.
  - `cloudSave()` draws the Cloud save row. It shows "changed N ago", a one-line summary of what the save holds,
    Download as JSON, and Wipe. Wipe asks with an inline "Keep it / Wipe it".
  - Summary line: Challenge = states that are "cleared" / all states; Gauntlet = the best (or team) run's wins;
    career = the sum of `matches` over names.
  - An exported `cloud` object holds the crypto. It is reimplemented from `net/account.rs` and `net/cloud_save.rs`:
    - code canonicalisation;
    - the 2^14 SHA-256 chain to the ed25519 seed;
    - the public key via WebCrypto (PKCS#8 import, JWK export);
    - the z-base-32 ID and tag;
    - box name = SHA-256("hst-cloud/box/1/" + public key);
    - lock = AES-256-GCM key, SHA-256("hst-cloud/key/1/" + seed);
    - blob = 12-byte nonce + ciphertext of `{"t": µs, "f": {name: text}}`.
  - The code is kept in localStorage `account.txt`, where the browser game reads it. It is never sent anywhere.
- "Erase everything" now names the account code in its confirm and in the row's label.
- `tools/cloud-save/worker.js`: a `DELETE /v1/<box>` route. It needs three headers:
  - `X-Key`: the public key in hex. Its hash must equal the box.
  - `X-At`: unix seconds, within 600 s of now.
  - `X-Sig`: ed25519 over `hst-cloud/wipe/1/<box>/<at>`.
  Anything else gets 403. CORS allows DELETE and these headers.
- `tools/cloud-save/test.mjs`:
  - wipe checks: unsigned, another account's signature, and a stale time each get 403; a signed wipe removes the box;
  - the site's `cloud` helpers are checked against values the game's Rust code produced for the code
    HST-7K3Q-9XMF-2PDA-V4CE: the account ID, the box name, and a blob the game sealed, which opens in JS.
- Worker deploy: deployed from this branch on 2026-12-09 (`npx wrangler deploy`, version 4ded236d). GET and PUT are
  unchanged, so the game's sync works the same; the new DELETE route is live for the site's Wipe.

## Verified

- `node tools/cloud-save/test.mjs` passes.
- Headless Chromium screenshots of the Player panel, with and without a code. The layout is fine, the tag is
  derived from the code, and the live server answered "Nothing saved yet".
- Against the live server, from Node with the site's own `cloud` helpers: a throwaway account's save stored, read
  back and unlocked; an unsigned DELETE and another account's signed DELETE got 403; a signed wipe emptied the box.
- In headless Chromium over CDP, with a test save on the live server for HST-7K3Q-9XMF-2PDA-V4CE: the row read
  "Cloud save · changed 2 min ago" and "Challenge 14 / 40 cleared · Gauntlet best 6 wins · 112 matches played";
  Wipe → Wipe it showed "Wiped. Nothing saved yet." and the server held nothing after. The tag #I8UWE6 matches the
  ID the game's Rust code makes for that code.

## Not verified / not 1:1

- No save made by a running game (desktop or browser) was viewed on the page: the saves used were made by the
  site's helpers and by the game's Rust seal in a test. Same format and keys, but not a live sync. Download was not
  clicked in the browser (headless has no download prompt); it writes the unlocked save as JSON.
- Browsers without Ed25519 in WebCrypto cannot open the cloud save. That is Chrome before 137, Firefox before 129,
  and Safari before 17. The row says so. There is no pure-JS fallback.
- The summary reads the Challenge, Gauntlet and career JSON by field names today (`states`, `best.wins`,
  `team.wins`, `matches`). If the format changes, the summary falls back to just naming the save.
- Pre-existing, not changed here: PUT on the worker is unsigned. Anyone who knows an account's public ID could
  overwrite its box. Filed as a follow-up: F128.

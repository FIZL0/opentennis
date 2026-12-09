# F128 Cloud save uploads need a signature

The cloud save server (`tools/cloud-save/worker.js`) now refuses a `PUT /v1/<box>` unless it carries three headers, or it
answers 403:

- `X-Key`: the account's public key in hex. Its hash must be the box name.
- `X-At`: unix seconds, within `SKEW` (600 s) of server time. Same window as the website's Wipe.
- `X-Sig`: ed25519 hex over `hst-cloud/put/1/<box>/<at>/<sha-256 of the body, hex>`.

The body hash is in the signed text, so an overheard signature can't be reused with other contents. Wipe and upload
share one signature check now (`putAllowed`, next to `wipeAllowed`). Size checks (413/400) still run first.

The game signs each upload: `upload_proof(account, blob, at)` in `crates/hst-base/src/net/cloud_save.rs`, and `put`
sends the three headers.

Checked:

- `tools/check.sh -p hst-base cloud_save`: 4 passed. This includes `uploads_are_signed`, and the local mock server now
  refuses unsigned PUTs, so the two-install sync tests go through the signature check too.
- `node test.mjs` in `tools/cloud-save`: ok. It checks that an unsigned upload, one for another account, one with other
  contents, and one with a stale time are refused, and a signed one is stored. The game's fixed signature (`GAME_PUT_SIG`,
  same constant in both test files) passes `putAllowed`, so the Rust and JS sides agree on the message.

A replay of the very same upload within 10 minutes is still accepted. It can only put back the contents the account
just sent.

## Not deployed

The worker is not deployed. Deploying now would stop every released game (2.3.0 and older, which send unsigned uploads)
from saving to the cloud. Deploy it once a release that signs uploads is out (follow-up task filed).

## Not verified / not 1:1

- Not checked against the original game: the cloud save is our own addition, so there is no original to match.
- Not run against the deployed Cloudflare Worker, because it is not deployed. The ignored `cloud_live` test is expected
  to keep passing against the old deployment, since it ignores the new headers. That is not run here.

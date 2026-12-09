# F129 Deploy the cloud save server's signed-uploads check

The cloud save worker in `tools/cloud-save` should only be redeployed once a released game signs its uploads.
Right now none does.

- Newest release tag is v2.3.0, and the workspace version in `Cargo.toml` is 2.3.0.
- F128 (commit `1649dafa`) makes the game sign uploads with the account key, and the server refuses unsigned ones.
  That commit landed after v2.3.0: `git tag --contains 1649dafa` prints nothing.
- So deploying the worker now would stop every 2.3.0 player from saving to the cloud.

Nothing was deployed and no files were changed. The task is blocked on an automatic check that waits for version
2.3.1 or later to be released, then reopens it.

Next session, once that release is out:

- Run `npx wrangler deploy` from `tools/cloud-save`. The config is `wrangler.toml`: worker `hst-cloud-save`, KV binding `SAVES`.
- Check that an unsigned upload is refused.
- Check that a signed upload from the new release is accepted.

## Not verified / not 1:1

- The deploy itself is not done yet. It waits on the release.
- No gameplay is involved, so there is nothing to compare with the original.

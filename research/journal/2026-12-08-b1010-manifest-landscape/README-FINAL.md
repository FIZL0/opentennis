# B1010 — installed web app locks to landscape

**Bug:** the home-screen web app's manifest declared `"orientation": "any"`, so an installed
OpenTennis could still turn upright even though the touch pad is landscape-only since B1005.

**Reproduced (before, main):** `python3 -c` reading `web/manifest.webmanifest` on main printed
`main orientation: any`.

**Fix:** `"orientation": "landscape"` in `web/manifest.webmanifest` (either landscape side, so the
phone can still be flipped 180°).

**After (this branch):** the same check prints `branch orientation: landscape`.

## Not verified / not 1:1

- Not tried on a real installed app: no phone in an unattended run. Android Chrome honours the
  manifest orientation for installed apps; iOS Safari ignores it (iOS stays landscape through
  B1005's in-page handling), so the change mainly affects Android/desktop-installed PWAs. A user
  with the app already installed may need to reinstall or wait for the browser to refresh the
  manifest.
- Front-end/platform behaviour, not gameplay: no comparison with the original applies.

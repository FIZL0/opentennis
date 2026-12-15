# B1169: web browsers stuck on an old offline build can't import the disc

## Problem

A web user on 1.6.2 could not import the ISO: "Couldn't import Hot Shots Tennis (USA).iso: TypeError: Failed to fetch".

## Cause

Two things, one of them the real blocker.

- **Storage full (the error the user saw).** `web/sw.js` `serve()` fetched the ~70 MB wasm from the network fine, but `cache.put` threw QuotaExceeded. The catch turned the whole response into `Response.error()`, so the page saw "Failed to fetch". Old builds' kept caches take the room the new build needs.
- **Stuck on 1.6.2 (contributing).** 1.6.2's `sw.js` `stage()` 404s on `logo.svg?v=…` and `icon.svg?v=…` (both gone in later builds), so it never stages a newer build. Its `first()` does `cache.addAll` of the shell including those two files, which fails on every request, so it never caches anything again.

With plenty of storage, Chromium still recovered from 1.6.2 on main: the browser updates `sw.js` on navigation, and the 1.6.2 page's own version check (`version.txt?server`) drops the caches and reloads. A second import worked. So being stuck on 1.6.2 alone did not block import; the storage-full case does, and an old build's kept files make it likely.

"Failed to fetch" is Chromium's wording (WebKit says "Load failed"), so the user is on a Chromium browser.

## Fix

- `web/sw.js` `serve()`: a failed cache put is logged ("hst: not kept") and the network response is still returned.
- `web/sw.js` `stage()`: a background download of a newer build that fails (storage full, network) deletes its half-filled cache instead of leaving tens of MB behind. It is retried on the next poll.
- `web/site.js` importer: on a download failure or a storage-full error, drop the kept builds' caches (`hst*`, as Refresh does) and import once more automatically. After a successful retry the page reloads (OPFS pack kept) and the game starts from the deployed build. If it still fails, a plain message is shown: storage full asks the user to free device space or clear the site's data, then reload and import again; a download failure asks to reload and import again, then clear the site's data if it still fails. The browser's error text is appended in both.
- `web/logo.svg`, `web/icon.svg`: tiny empty stand-ins, so 1.6.x service workers can stage the current build and cache their shell again. `tools/web.sh` is untouched.

## Verified

Method: released `web.tar.gz` of v1.6.2 (1b791d9) and v2.5.1 (f60d646, current; its `sw.js`, `site.js`, `worker.js`, `index.html` match main) served on localhost by `scripts/serve.py` (`http.server` plus `Cache-Control: no-cache`, like a CDN revalidating; plain `http.server` gave heuristic caching and mtime 304s that served old files). Headless Chromium was driven over CDP by `scripts/sw_visit.mjs`: one visit per profile, ISO picked via `DOM.setFileInputFiles` on `#iso`. `QUOTA=<bytes>` sets `Storage.overrideQuotaForOrigin`; `JUNK=<MB>` plants a stale `hst-0ldbuild` cache standing in for an old build's kept files.

Before (main, v2.5.1):

- Fresh profile, `QUOTA=60` MB: "Couldn't import … TypeError: Failed to fetch" (the exact error).
- `QUOTA=300` MB with a 230 MB stale cache from an earlier visit: same "TypeError: Failed to fetch".

After (patched copy of v2.5.1, `wfix`):

- `QUOTA=300` MB + 230 MB stale cache: imported (`disc.pack` 170,820,213 bytes in OPFS, stale cache gone, page reloaded into the game).
- `QUOTA=60` MB (disc cannot fit at all): the clear storage-full message instead of "Failed to fetch".
- 1.6.2 profile (imported under 1.6.2), then visited the patched build: reached v2.5.1 (header "v2.5.1 - f60d646", new `sw.js`, `site.js` has the fix) and imported. Server log: `logo.svg?v=f60d646` and `icon.svg?v=f60d646` now 200 where main gave 404, so 1.6.2's stage succeeds.

## Not verified / not 1:1

- The user's own browser and device were not run. Their exact quota and browser version are unknown. The Chromium storage-full case reproduces their error text, but not necessarily their cause.
- Safari and Firefox were not run. Their error texts ("Load failed" and the Firefox equivalents) are matched by the message regex but untested.
- Headless Chromium has no WebGL, so the game itself was not started after import; only the import and the reload path were checked.
- Real GitHub Pages CDN timing was not tested. A first `addAll` within the CDN's 10 min max-age right after a deploy could still cache an older shell file. Not changed here.

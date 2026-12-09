# F120: Discord banner shows the online count

The website's Discord banner (the `.discord` banner at the top of `#disc` in `web/index.html`) now appends " N online now." after the banner text.

## What it does

- The count comes from `presence_count` in `https://discord.com/api/guilds/1560263369108365403/widget.json`, fetched client-side right after the banner markup.
- The discord.gg/kCkz5hFNXG link is kept as it was.
- Not used: the JSON's `instant_invite`, member names and avatars. No iframe.
- The count shows only when `presence_count` is a positive integer.
- A fetch error, a non-OK response, or a missing or zero count leaves the banner as it was. The empty span stays empty.

## Why the browser fetch works

Discord's widget endpoint returns CORS headers (`access-control-allow-origin` echoes the origin), so the fetch works from any origin. No CSP on the site blocks it.

## Verified

- Headless Chromium, serving `web/` with `python -m http.server`: the DOM shows " 6 online now."
- Headless Chromium, with discord.com mapped to an unreachable address (`--host-resolver-rules`): the banner text is unchanged and the span is empty.
- Only headless Chromium was checked. Firefox and Safari were not.

## Not verified / not 1:1

None. This is a website feature with no counterpart in the original game.

# T154 Release notes thank outside contributors

`tools/release.sh` builds a "Thanks to @a, @b" line (`thanks_line`) and puts it after the "New in" list in the
GitHub release body, and prints it in the dry run. Where the handles come from, since the last full release tag:

- commit authors, except FIZL0, Claude (`*@anthropic.com`), github-actions and `[bot]` accounts. A
  `users.noreply.github.com` address gives the handle directly. For any other address the script asks GitHub
  (`gh api repos/…/commits/<sha>` → `author.login`). If that finds nothing, it prints a warning to add the handle to THANKS.
- `Co-authored-by` trailers that have a noreply address.
- `THANKS="a b"` (a leading `@` is fine).

Each handle appears once, compared without case, in the order found. If the list is empty, no line is printed.

Checked: `HST_RELEASE_RAW_NOTES=1 tools/release.sh 9.9.9 dry` printed `Thanks to @xulthikrorth-hue`. With
`THANKS='monkeyx-net xulthikrorth-hue'` it printed `Thanks to @xulthikrorth-hue, @monkeyx-net`. A range with only
FIZL0/Claude commits printed nothing. Over the whole history, the gmail-address commit resolved too.

## Not verified / not 1:1

- No real release was made, so I haven't seen GitHub list the avatars under Contributors. That depends on GitHub
  picking up the @mentions in the body.

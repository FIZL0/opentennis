# B805: Continue screen cards and older-version saves

## Cards

The save cards were scaled up to 3x to fill the room, so a single save filled the whole screen. The grid is now laid out as if the five saves the game keeps were all there, with the scale capped at 1.25. One save's card is therefore the same size as one of five. The cards sit in reading order, centred.

The layout test now also checks that the scale does not change with the number of saves, at every aspect ratio from 9:19.5 up to 32:9.

Screenshots of the screen with one save and with five saves, at 16:9 and 4:3, are in `context/b805/` (not committed). They come from the new sample names `continue-screen-one` and `continue-screen-five`.

## Older-version saves

- The build check is gone from the resume check. A save still refuses to resume when its rules or match rate differ, or when its mods have changed.
- A file whose header does not read is still left out of the list. A file whose body does not read still shows "Can't read it".
- Resuming is now all or nothing. If the saved state does not read into the match (another build's layout, or a damaged file), the match is put back as it was set up. It starts from its first point with the saved players, court and umpire, and a warning goes to the log.
- The save test stamps the save with "1.11.0-beta.1", then writes, reads and resumes it bit for bit. It also checks that a state with damaged later parts, or one cut short, leaves the fresh match's state hash unchanged.

## Main menu Continue tile

The line is now generic: "Pick up where you left off" for one save, and "N saved matches to pick up" for several. It no longer names the players.

The old list-style main menu (only shown with HST_MAIN_STYLE=list) still names the save in its card and panel. It is left as it was, since those files are not part of this task.

## Not verified

- The menus are ours, not 1:1 with the original, so there was nothing to check against the original.
- Not tried with a real save file from an older release. The test stamps a current save with an older version instead. A real older save whose state layout changed takes the fresh-match fallback, which is covered by the damaged-state test.
- When the fallback happens, the player is not told on screen, only in the log.

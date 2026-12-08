# B983: instant replay marker and button hints

During an instant replay, and after a point, we drew nothing. The original shows a replay marker, a
"Skip" hint, and a "Replay" hint for □. This entry covers the port of those three, what the original
does, and what is still not 1:1.

## Bug / reproduction

- Before: our port drew nothing during an instant replay or after a point. Captures: `context/b983/before43/`
  and `context/b983/before219/`, taken with the release binary of the pre-change code, keyboard P2, Space
  presses asking for replays. Keyed captures are listed in `context/b983/keys_before*.txt`.
- After: `context/b983/after43/` and `context/b983/after219/` show the replay marker and Skip.
  `context/b983/ask43/` and `context/b983/ask219/` show the post-point □ Replay hint.
- All of these are `--shot` runs at 960×720 (4:3) and 1680×720 (21:9).

## What the original shows

Captures: `context/b983/run4` and `context/b983/run5` (PCSX2, 0.1× speed, save-state slot 3, P1 human,
replay asked with □).

- **Marker.** During a replay's serve and rally, a gold "Replay" picture is drawn at the top centre. It is
  the disc's own in-panel archive picture, 128×32, drawn 1:1, centred, top about y16 of a 640×448 frame.
  It pulses (full, faint, gone, full). The pulse period is not pinned down: the samples are sparse. It
  seems frame-based and keeps going through cutaways.
- **Bottom hints.** "△ Change Camera ○ Skip" in white outlined text, ending at about x543, y410 to y427.
  There is no ✕ hint, though ✕ also skips.
- **Point call banner.** During the replay's point call banner, neither the marker nor the hints show.
- **Post-point.** "□ Replay" sits at the top right, text ending about x567, y28 to y42. It appears when the
  scoreboard's pause ends, about 31 ticks into the post-point, and stays through the score show. It also
  appears after a replay while more are allowed. It does not show after faults.
- **Key sheet.** The in-panel key-assign sheet holds the words "Skip", "Replay", "Change Camera" and
  "End Demo".

## What we did

- New `crates/hst-play/src/play/instant_replay/hints.rs`, registered from `key_hints::plugin`.
- The marker is the disc picture, read from the user's ISO at runtime. Nothing is committed.
- "○ Skip" shows during a replay's serve and rally.
- "□ Replay" shows while `instant_replay::askable` says □ would ask. Both hints hide while paused.
- Chips are drawn per device with `legend::chip_image`:
  - keyboard: the bound key;
  - touch: PlayStation symbols;
  - pad: its own face button for the action, so it follows rebinding and the ✕/○ swap.
  Each chip sits on a dark pill, as `camera_hint` does.
- Layout: "□ Replay" is pinned to the right edge (`Anchor::Sides`), clear of the touch pad's shoulder row.
  Skip and the marker sit on the centred 4:3 screen (`Anchor::Top`).
- Unit tests: `shows_as_the_original`, `chips_follow_the_device_and_bindings`, `hints_lay_out_at_any_aspect`.
- Touch pad (`touch_pad.rs`, `web/touch.js`): □ is labelled "Replay" and shows in a match only while
  askable. It stays hidden during serve and rally, as before.
- Settings → Controls: □ is now described as "Replay last point / menu delete".

## Not verified / not 1:1

- **Marker pulse.** Not reproduced. Ours is steady. The period still needs measuring. Follow-up: B983a.
- **"△ Change Camera".** Omitted, because the replay camera switch is not ported. Follow-up: B992.
- **✕ hint.** None, matching the original, although the task line mentions ✕.
- **Style.** We use a pill backdrop, not the original's outlined text. This is our own glyph style.
- **Duplicate (fixed after review).** The F107 key-legend "Replay" entry is gone; the top-right hint covers the keyboard, so the
  prompt no longer appears twice.
- **Pad and touch chips** are checked by unit tests only. The `--shot` captures are keyboard.

# B1171: virtual pads have no Guide button

Task: bot virtual pads (`tools/vpad.py`) must never be able to open Steam
Gaming Mode (desktop Steam opens it on a Guide hold of 2 s or more). Report:
still broken after B1170.

## Why B1170's check missed it

- B1170's check proved only that desktop Steam no longer wraps a freshly
  started vpad with the new fake USB id (09da, from SDL's built-in ignore
  list), on that day's Steam/SDL. It never removed the danger: the pad still
  had a Guide button (BTN_MODE), and `vpad.py` still accepted `down guide` and
  a long `press guide`. The guard was only "Steam can't see it".
- That guard fails whenever Steam does see a pad: vpad servers started before
  B1170 merged kept the old 1209/045e ids (the 11:00:39 Gaming Mode incident in
  B1170's own journal was dismissed as "likely another slot's pad still on
  main's code"; that is this hole), a Steam update can change SDL's ignore
  list, or SDL hints in some environment can let the pad in.
- B1170's check tested the Steam side for one pad at a time, not the pad's
  ability to send Guide at all.

## Before (main's code)

Check: `research/vpad_guide_check.py <vpad.py>`. It starts the pad under
`HST_PCSX2=2`, grabs the evdev device at once so desktop Steam reads nothing,
and sends `press guide 50`. Result on main's `tools/vpad.py`
(`context/b1171/before.txt`):

```
HST vpad 2: BTN_MODE in caps: True
key events after 'press guide 50': [('BTN_MODE', 1), ('BTN_MODE', 0)]
FAIL: the pad has a Guide button a bot can hold
```

## Fix

- `tools/vpad.py`: BTN_MODE removed from the pad's capabilities and the
  `guide` name; `guide` is refused with a message. New command
  `togglepause [ms]` (held at most 300 ms) presses an extra button (BTN_C,
  SDL joystick button 2) that no PS2 input is bound to. `tools/vpad.py mapping
  [N]` prints an SDL gamepad mapping line for pad N (SDL's own guess for the
  pad, plus misc1 = that button).
- `tools/pcsx2-hst.sh`: copies get `SDL_GAMECONTROLLERCONFIG` from
  `vpad.py mapping N` (also passed through `hyprctl exec`), and
  TogglePause = SDL-0/Misc1 (was SDL-0/Guide).
- `tools/pine.py` pause/resume send `togglepause 50` / `togglepause 100`.

Why not Select + L3 (the brief's example): tried first. PCSX2 copy 2 with
TogglePause = L3 & Select paused and resumed, but the game's P1 pad word
(read over PINE) showed L3, then Select+L3 (low bits 0x2, 0x3), before the
pause took hold: the game sees the chord (Select is the in-match camera
switch). PCSX2 only binds SDL gamepad names (raw "Button2" never fired), and
SDL's guess maps no extra button, hence the explicit mapping with Misc1.

## After

- `research/vpad_guide_check.py` on the new `vpad.py` (`context/b1171/after.txt`):
  BTN_MODE in caps: False; no key events after `press guide 50`; server
  says "refusing guide"; PASS.
- PCSX2 copy 2 (v2.9.52), save state 5 (`context/b1171/after_pcsx2.txt`):
  `pine.py pause` then `resume`, 3 cycles: paused with vsync frozen, resumed
  with vsync moving, every time. Raw `togglepause` toggled pause 3 of 3 times.
  The game's P1 pad word showed no button bits during pause or resume (Select
  = bit 0x1 and L3 = 0x2 do show when pressed on their own).

## Not verified / not 1:1

- Not a gameplay port; nothing to match against the original.
- Did not replay a Guide hold against desktop Steam (it would open Gaming Mode
  on the user's desktop). The pad can no longer send Guide at all, so there is
  nothing to hold.
- The user's own PCSX2 (no `HST_PCSX2`) keeps its own TogglePause (keyboard
  Space); unchanged.
- Other slots' vpad servers already running on old code keep a Guide button
  until they restart (`pcsx2-hst.sh` stop/start of each copy).
- If a PCSX2 build ignored `SDL_GAMECONTROLLERCONFIG`, `pine.py pause` would
  fail loudly ("pad pause key didn't pause PCSX2"), never hold Guide.

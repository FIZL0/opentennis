# B1170: runner bots' virtual pads reached desktop Steam

On 2026-12-14 at 23:28, while B1168 drove PCSX2, a runner task's virtual pad
(`tools/vpad.py`) opened Steam Gaming Mode and launched GTA VI on the desktop.

## Cause

- `vpad.py` made a uinput pad: no `HST_PCSX2` gives "Microsoft X-Box 360 pad"
  045e:028e; `HST_PCSX2=N` gives "HST vpad N" 1209:500N. Both have a Guide
  button (BTN_MODE). `pine.py` pause/resume presses it, so it must stay.
- Desktop Steam opens every gamepad SDL lists (`logs/controller.txt`: "Local
  Device Found ... sdl://5", "Product: HST vpad 97") and re-emits it as its own
  pad 28de:11ff "Microsoft X-Box 360 pad 1".
- The desktop's Guide-hold hook (`~/steam/bin/gamepad-stay-awake`) skips uinput
  pads except vendor 0x28DE, so the re-emitted copy counts as a person's pad. A
  2 s Guide hold opens Gaming Mode; then ✕ presses reach Steam's UI.
- The task's suggested fix (a non-Xbox name or vendor) was not enough. Steam
  wrapped the 1209 pad too. BUS_VIRTUAL and dropping Guide did not stop it.

## Before (main's code)

Check: `context/b1170/steam_sees.sh` (starts a vpad with desktop Steam running,
lists devices that appear).

- No `HST_PCSX2`: new "Microsoft X-Box 360 pad" 045e:028e and 28de:11ff
  "... pad 1". FAILS: Steam wraps it.
- `HST_PCSX2=97`: "HST vpad 97" 1209:5061 and 28de:11ff. FAILS too.
- The Guide hold itself was not replayed on main: it would shut down the user's
  desktop Steam and open Gaming Mode. The re-emitted 28de pad is the condition
  the hook acts on.

## Fix

SDL (Steam's and PCSX2's) has a built-in list of USB ids it never treats as
joysticks. Now:

- vpad pad N uses vendor 0x09da and product N from ten ids on that list: 054f
  1410 3043 31b5 3997 3f8b 51f4 5589 7b22 7f2d (pad 0 has no `HST_PCSX2`).
  Name "HST vpad N" (or "HST vpad" for pad 0).
- `tools/vpad.py id [N]` prints the id as SDL wants it. N > 9 is refused.
- `tools/pcsx2-hst.sh`: copy N sets `SDL_JOYSTICK_BLACKLIST_DEVICES_EXCLUDED`
  and `SDL_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT` to its pad's id (also passed
  through `hyprctl exec`). The user's own PCSX2 lets in pad 0 only. This
  replaces the old 1209 ignore list.

Rejected: names SDL skips (" Motion Sensors", " IR": PCSX2's SDL3 skips them
too, with no override); Wacom ids (udev/libwacom would make the pad a cursor
tablet); impersonating 28de:11ff (the hook treats 0x28DE as real).

## After

- `steam_sees.sh`: pad 0 gives only "HST vpad" 09da:054f; pad 2 only "HST vpad
  2" 09da:3043. No 28de device; Steam's `controller.txt` never names them. All
  ten 09da ids checked: Steam re-emitted none.
- `context/b1170/after.sh` (Steam and `gamepad-stay-awake` running): Guide held
  3 s, released, ✕ pressed twice, for pad 0 and pad 9. No Steam device. Pad 0
  run: gaming-mode starts 74 -> 74, nothing launched.
- PCSX2 copy 2 (v2.9.52, SDL3) with the new id: emulog "Opened gamepad ... HST
  vpad 2", rumble supported. `pine.py` pause and resume via Guide both work.
- Side effect: hst (SDL pads since B788) no longer sees agents' vpads either.
  No tool drives hst through vpad.py (keyed runs use the keyboard).

## Incident during the check

At 11:00:39 (2026-12-15) Gaming Mode opened (`gaming-mode.log`) during the
pad-9 `after.sh` run. It was not that pad: its Guide was released at about
11:00:41, the hook acts on release and skips 09da pads, and Gaming Mode
enumerated pads at 11:00:46 without it. Likely another slot's pad still on
main's code (s3's "HST vpad 3" 1209:5003 was wrapped by Steam then), or the
user's own controller. Left running, since the user may be in it.

## Not verified / not 1:1

- Not a gameplay port; nothing to match against the original.
- The full original chain (Guide hold, Gaming Mode, ✕ launches a game) was not
  replayed on main's code; the before check shows the re-emission it needs.
- Steam's SDL ignore list may change in a Steam update. Re-run
  `context/b1170/steam_sees.sh` if bots reach Steam again.
- Pads above 9 have no id (refused with an error).

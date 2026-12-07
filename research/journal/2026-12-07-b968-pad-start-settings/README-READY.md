# B968 — a controller's Start on the main menu opens Settings, not the tile

## Finding
The menu code alone already did the right thing for a pad: `start_settings_back` / `start_settings_every_row`
press a pad's Start (Start + ✕) and land on Settings, and `main_step` runs `start_settings_step` before the
tile's ✕. So the tile being chosen must come from a *second* press in the same frame.

This machine's controller is a Steam Controller (puck, `hid_steam`): with Steam closed its interfaces are
kernel keyboard + mouse devices ("lizard mode") that type keys for buttons. A Start that also types Enter
was harmless before B966 (Enter was Start too) and since B966 is the keyboard's ✕. `step_sys` steps the
keyboard first, so its ✕ opens (or squashes) the highlighted tile before the pad's Start is read.

## Fix
`Menu::start_wins` (start_settings.rs), called in `step_sys` for every device after its presses are read:
when a controller's Start went down this frame on the main menu (`start_opens_settings`), a pad's Start
press loses its ✕ (Settings only) and the keyboard's ✕ that frame is dropped. A pad's ✕ (no Start) still
chooses the tile; keyboard Enter = ✕ and N = Start are unchanged. Whether it's the main menu is read once
as the frame begins, so N + a pad's Start together don't let the pad's ✕ reach the Settings page (review).

## Before / after
`start_settings_pad_start_only`: one frame of keyboard ✕ + pad Start. With `start_wins` emptied (= main):
`the keyboard ✕ typed with the pad's Start: left: Chars, right: Display` (Gauntlet tile opened). With it:
passes; the pad's ✕ and the keyboard's ✕ still open the tile. (`Chars`: the keyboard ✕ opened Gauntlet,
then the pad's Start + ✕ went on from Gauntlet's page to its character select.)

## Not verified / not 1:1
- reproduced: no on the real controller — no gamepad was connected during the run, so which key the
  controller types for Start (Enter assumed) and whether it lands in the same frame as the pad's Start is
  unverified. If the key arrives a frame later it would reach the Settings page instead of the tile.
- The main menu is ours to design (PLAN.md); nothing to match against the original.

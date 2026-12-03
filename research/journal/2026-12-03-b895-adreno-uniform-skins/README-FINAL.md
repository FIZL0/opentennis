# B895: players invisible on Adreno 740

GitHub issue 4: on a Retroid Pocket Nova (Adreno 740, Qualcomm Vulkan driver dated 12/27/23) the players are invisible. The reporter confirmed that setting `uniform_skins = on` in debug.txt fixes it, with GPU preprocessing either on or off.

## Before

`choose_skin_buffers` in `third_party/bevy_render/src/lib.rs` turned uniform skins on by default only where `gpu_preprocessing_blocked` is true: Adreno 730 and older except 720, Mali drivers below 48, or the game forcing CPU preprocessing. The Adreno 740 matched none of those, so its skins stayed in storage buffers and the players drew nowhere.

## Change

A new `uniform_skins_by_default` turns uniform skins on for every Adreno on Android (adapter name starts with "Adreno (TM) ", checked by the new public `is_adreno_name`), and wherever `gpu_preprocessing_blocked` is true. The GPU preprocessing choice is untouched. The debug.txt switch `uniform_skins = on/off` (UNIFORM_SKINS_SWITCH 1/2) still overrides the default. The doc line in `crates/hst-base/src/mod_debug.rs` now describes this.

## Test

bevy_render is not a workspace member, so the test lives in `crates/hst-base/tests/uniform_skins.rs`. It checks that Adreno 740, 732, 730 and 642L names give true, and that NVIDIA, AMD, Mali, PowerVR, "Qualcomm(R) Adreno(TM) X1-85 GPU" (Windows on Snapdragon) and an empty name give false. `tools/check.sh -p hst-base --test uniform_skins`: 2 passed.

Desktop is unchanged: the Adreno arm is gated by `cfg!(target_os = "android")`, so the desktop default is the old one.

## Not verified / not 1:1

- No Adreno 740 device here. The fix on the reporter's hardware is unconfirmed until they answer on issue 4. Ask them to delete debug.txt and confirm once a build with this change is released.
- The desktop log line was checked by reading the code path (Android-only gate), not by a desktop run.
- The renderer's info line still says "(CPU preprocessing on this driver)" on Adreno 732 and newer, although preprocessing stays on the GPU there. `renderer/mod.rs` was not on this task's file list, so it was left alone.
- Rendering only; no gameplay effect.

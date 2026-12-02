# B830a — cause of the pink menu-hand sliver after an early match quit (still not reproduced; one class of causes ruled out)

State: done as a finding. No fix; the reset from B830 stays as it is. The cause is still unknown.

## Task

Find the cause of the pink hand sliver. B830 only added a reset on page open, so this task looks for the real cause.

- Follow the B693-style lead: fade/alpha or mirror state left on a shared mesh or material by the intro.
- Walk match select, tournament select and settings after an early quit.
- Check that the reset on page open causes no one-frame flicker.
- Replace the test that spoiled the hand by hand with one that really quits a match during the intro.

## Finding: no match state can reach the menu's hand in the game's own world

- The mode switch (`crates/hst-play/src/mode.rs`, teardown) despawns every entity the match made and removes the game's crates' resources, the hand's `Cursor` included. The next menu start runs `cursor::setup` again. That gives a new hand with its own materials, meshes, textures and bind poses, read from the disc. So a menu hand never lives through a match.
- So B830's premise (a hand that a match "left behind" bent or tinted) can't happen in the main world. The old test `hand_look_comes_back_after_a_match_left_early` spoiled a hand that the game would have thrown away. It modelled a state the game never reaches, so it is replaced (see Test).
- B693-style lead, checked and ruled out. B693's cause was a fade that snapshotted and restored whole `GsKey`s (the mirror flag). The hand uses `StandardMaterial`, not `GsMaterial` or `GsKey`.
- The intro's "Start the Match!" banner is built by the same `effects::model`, but it gets its own materials, meshes and textures.
- `textures::add_mtl` never shares an image between models: each call adds a new one.
- `effects::pose` only writes the effect's own joints, morph weights and material alphas.
- Nothing is shared between the banner and the hand.
- Still untested: render-world (GPU-side) state, which the mode switch keeps (pipelines, mesh allocator slabs, skin buffers, uploaded textures). A stretched sliver would fit a few vertices or joint matrices thrown far out on the GPU side. This can't be checked without a repro.

## Walk after an early quit

Release build at e657515, run offline (`unshare --net`), with a fresh data folder holding a copy of the user's `settings.txt` (4× AA, 120 fps, upscaled textures; no texture pack files). `HST_INTRO=1`, a hidden `--shot` window driven by `HST_KEYS=@file`.

- Doubles daily tier 1, Save and Quit 6 s in. The intro had been skipped by the start key. Back on the Daily page, the hand is normal. Moved to tier 5 "vs Ashley & Big Chief" with its Match conditions preview (the user's exact screen): normal.
- Match page, Tournament "Who's playing?": hand normal.
- Settings: draws no hand.
- A Singles daily start: the intro ran short again (the banner showed right after loading). A quit in the middle of the court flyover was not done in this session. B830's second round did quit during the flyover and during the banner, and the hand was also normal there.

## Flicker check

- Frame-by-frame window captures (45 consecutive frames) of the Daily page opening from the clubhouse after the quit. The hand is whole in every frame from the first one it shows on. No blank or bent frame. This is the reset's path for a hand back on screen (B830's `away` trigger, the same `restore` as on a page change).
- From reading Bevy's render-asset code (`third_party/bevy_render/src/render_asset.rs`): a re-extracted texture or mesh is dropped and prepared again in the same frame. No `RenderAssetBytesPerFrame` limit is set anywhere in the game, so it never waits a frame. The reset's re-uploads therefore can't blank the hand for a frame.

## Test

`crates/hst/src/play/main_menu/cursor_tests.rs`: `hand_after_a_match_quit_during_its_intro_is_a_fresh_one` replaces `hand_look_comes_back_after_a_match_left_early`.

It runs the game's real mode switch (`hst_play::mode`):

1. Menu, with its hand made.
2. Match: the match's own pause-menu hand, and the intro's banner model from the disc, posed frame by frame.
3. The match quits 30 frames into the banner (of 90) by `AppExit`, which the switch turns into the way back.
4. Menu again.

Checks:

- The old hand's entities are gone.
- No banner or match-hand parts outlive the match.
- The new hand equals one made in an app that never ran a match, part for part: vertex data, indices, materials, texture pixels, bind poses, joints and turn.

It passes in about 0.5 s. It is skipped without the ISO. `a_new_page_puts_the_hand_back` is kept.

No code change to the reset: it does no harm and showed no flicker.

## Not verified / not 1:1

- The cause: still not reproduced. The GPU-side (render world) leftover idea is unproven.
- If the user sees it again, these would help: a screenshot, the `hst-log.txt` from that launch, and exactly when they quit (during the flyover, the banner, or the first point).
- The intro's flyover was skipped in this session's runs, because the start key also skips it. A quit in mid-flyover was only done in B830's runs.
- The new test runs without the renderer, so it cannot see render-world state. It covers the main-world side only.
- Menus are ours to design, so nothing was compared with the original.

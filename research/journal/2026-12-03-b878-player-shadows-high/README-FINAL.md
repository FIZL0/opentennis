# B878: players' shadows gone on High since B871

Problem: on High, no shadow at all under the player on a clay court, since B871 (user, 2026-12-03, screenshot context/notes/uploads/20261203-140743-image.png). B871 projects each player's own sharp shadow texture onto the ground (see `research/journal/2026-12-03-b871-sharp-player-shadows/`).

Repro:
- `--play` matches on disc courts showed the B871 shadow fine: courts 1, 2, 3, 9 (clay), 4, 7 (hard), 10 (grass). Also with a copy of the user's settings (incl. the HD texture pack) and a mod character.
- A match started from the menu showed no player shadow for anyone. The run used `HST_MENU=confirm` and `HST_KEYS` `7:KeyK 9:Space 11:Space 13:Space 15:Space 17:Space 19:Space 21:Enter` (1P ready, CPUs added and readied, start), Random Court, and a copy of the user's settings.
- `HST_PREWARM=0` changed nothing, so the pipelines.json record from B876 is not the cause.

Cause:
- Temporary logging showed the player cameras active and framed, the meshes on the camera layers and out of the sun's map, and the ground draws spawned with the right darkening.
- A debug red fill on the ground draw showed in `--play` but never in the menu match.
- The ground draws' parent was invisible, and that parent sat under the hidden layout court a court mod uses (`court_mod::DiscCourt`, M8f6). The disc court is set up for sim and weather but not drawn.
- The user's Random Court picks among installed court mods (e.g. gag_c20_city). So the shadows went onto hidden ground, while the players had already left the sun's map. Result: no shadow at all.

What changed:
- `crates/hst-base/src/shadow/players.rs`: new `ground_drawn`. The players leave the sun's map and their cameras run only while the ground's court root is shown (InheritedVisibility). Otherwise (a court mod, or no ground) they stay in the sun's map, as on a court without a shade frame. `bodies` and `fit` use it.
- Test `shadow::players::tests::on_high_a_player_shadow_is_drawn` (needs the disc fixture): on High a player's camera is on and framed so every joint lies inside its picture, its meshes are on the camera's layer and out of the sun map, and its ground draw is spawned under the court and shown. With the court hidden (court mod), the camera goes off and the player is back in the sun's map. Checked that it fails with the visibility check removed.

Checked by eye:
- Menu matches on two mod courts (an indoor wooden court, gag_c20_city) show the players' shadows again, as the sun map's soft shadow: `context/b878/run17/`.
- `--play` High on court 1 (clay) and court 4 (hard), serve and rally: the sharp B871 shadows are unchanged: `context/b878/run18/`.
- Low is unchanged (court 1, `context/b878/run18/c1-low.png`).
- The original's look was compared in B871 (`context/b871/ps2/`). The disc-court path is unchanged here, so no new PCSX2 capture.

Release: no release shipped B871 (the latest tag v1.11.0-beta.1 lacks it), so no release-note line.

## Not verified / not 1:1
- On court mods the players get the sun map's soft shadow, not B871's sharp one. The per-player shadow is drawn on the disc court's ground triangles, which a court mod doesn't draw. Drawing it on the mod's own ground is a follow-up: B879.
- Not confirmed that the user's exact screenshot was a court mod. Their log was overwritten by my runs before I read it. Their settings' Random Court with installed court mods, and the menu repro, match the symptom.
- The test can't render on the GPU, so "non-empty coverage" is checked as the camera framing every joint inside its picture, not by reading the texture back.
- Original PCSX2 not re-captured (see above).
(e) The sun-map fallback covers a missing or hidden ground (the cause found here). A per-player camera that renders nothing for other reasons, such as a pipeline miss or a texture never written, is not detected at runtime; the GPU result isn't readable from the sim.

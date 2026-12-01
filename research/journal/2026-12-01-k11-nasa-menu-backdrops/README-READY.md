# K11 concept round 2: NASA photo backdrops for the menus

State: READY. The person picks an option on the concept page.

Concept page: https://claude.ai/artifact/B2jaMrpy4MRfqKZwMVsJ9k (version 2, same link as round 1).
Run page copy: context/notes/concepts/K11.html

## Ask

Round 1 options (trophy models and drawings, Kenney prompts and icons) were all dropped. Redo only the NASA
public-domain Earth and space photos: blurred and colour-matched to sit behind our menus, the way the original
game used a soft photo behind its Challenge Mode. Show before/after on our real screens at 2-3 blur/tint
strengths, with each photo's NASA source link and public-domain note.

## What the original does

Looked at in PCSX2 copy 2, booted fresh from the ISO, load data 1, then Hot Shots Challenge. Challenge Mode sits on
a daylight photo of Earth from orbit. The photo is small, so it reads soft when blown up. Colour is close to natural
with a slight blue. Panels over it are see-through navy with fine horizontal lines. Other menus (Game Selection,
data select) use a grid pattern, not photos. Screenshots: context/k11/c4.png (Challenge Mode), context/k11/ds.jpg
(other menus).

## Method

- Our screens shot with tools/shot.sh: HST_MENU=challenge-list, gauntlet-ladder, tour-standings; main, online and
  tour-champion for the survey.
- To lay a photo exactly behind our panels, a temporary uncommitted local switch drew the stage (arena.rs) and the
  bracket sky's gradient and stars (tour_screen.rs) as one flat colour from an env var. Each screen was rendered with
  a black and a white backdrop. The see-through amount came from their difference, and the photo was composited into
  it. Beams, cup glow, legend and panels stay on top. The switch was reverted (git status clean).
- tools/shot.sh only forwards HST_* variables, so such a switch must be named HST_...
- The composite script and images live in the session scratchpad only. Nothing from them is in the repo.

## Strengths shown

Blur radius at 2048 px wide, share of the screen's own colour, darkening:

- A Soft: 5 px, 20%, 15% darker
- B Mid: 12 px, 40%, 30% darker
- C Deep: 24 px, 60%, 45% darker

All three add 15% desaturation. Tint colours: Challenge navy, Gauntlet red-gold, Tournament plum. The tournament
star photo was brightened 2.4x first, because blur washes out single stars.

## Photos

All are NASA astronaut photos: US government works, public domain. Credit NASA anyway. No NASA logo or implied
endorsement.

- Challenge (daylight, closest to the original): Cloudscape Over the Philippine Sea,
  https://commons.wikimedia.org/wiki/File:Cloudscape_Over_the_Philippine_Sea.jpg
- Challenge night alternative: ISS044-E-45215 Milky Way,
  https://commons.wikimedia.org/wiki/File:ISS044-E-45215_Milky_Way.jpg (NASA Earth Observatory 88026)
- Gauntlet: Sunset from the ISS (Expedition 23 crew),
  https://commons.wikimedia.org/wiki/File:Sunset_from_the_ISS.JPG
- Tournament: ISS-41 Milky Way, https://commons.wikimedia.org/wiki/File:ISS-41_Milky_Way.jpg (station hardware
  cropped out)

Looked at and left out:

- ISS-47 and ISS-56 limb photos: station hardware across most of the frame.
- ISS-42 Starry Night: taken by an ESA astronaut, licence less clear.
- iss073e0982261: taken for JAXA.

Main menu already has its own soft photo. Champion page, Online and other grid screens stay as they are, since the
original used grids there.

## Build sketch

- Photos ship pre-blurred and tinted at the chosen strength, about 40-70 KB each at 1280x720.
- Loaded like the splash logo (include_bytes).
- Cover-cropped to any window shape, never stretched. Our drawn sky is the fallback.
- Files: arena.rs, tour_screen.rs, new crates/hst/assets/backdrops/*.jpg, CREDITS.md.

## Recommendation

B Mid, with the daylight cloud photo on Challenge (night shot as second choice), sunset on Gauntlet, Milky Way on
the bracket. Mid keeps each photo recognisable and keeps the text on the open left side of Challenge and Gauntlet
clean. The original had no text straight on its photo; ours does.

## Publishing note

`agent-runner publish-page` failed on a 1.6 MB file with inlined images, because its one-shot would not read a file
that large. The page was published with the Artifact tool as a page plus img/ files to the round-1 artifact URL.
The inlined copy is the run page's copy.

## Not verified / not 1:1

- The mocks are composites of screenshots, not the game drawing the photos. Real blur in the renderer (or
  pre-baked) may differ slightly.
- The original's blur and tint were judged by eye from one PCSX2 screenshot. The photo's own resolution was not
  measured.
- The original's see-through navy panel lines are not reproduced. Our panels are opaque.
- Composites were taken at shot time 3 s. Twinkle and animation differences between the black and white renders
  could leave faint specks. None seen.

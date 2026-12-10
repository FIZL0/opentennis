# B1074 — main menu start with many mod characters

- **Task:** the menu's start-up with 81 mod characters held frames 0.4–0.8 s (B1069's measurement), so Save and Quit came back slowly and the "Saving..." dots stopped.
- **Reproduced: partly.** On this machine, with 81 characters and an HD pack, a fresh menu start (cold launch, or the menu after a `--play` match) ran in 5 frames over ~290–315 ms, with single start steps of 92–165 ms ("start: read_text" and "start: setup" over 50 ms in the log). The 0.4–0.8 s did not reproduce (likely machine load during B1069). The menu coming back from a menu-started match (kept menu) was already cheap.
- **Cause:** three bits of main-thread work in the fresh menu start:
  1. each mod character's power grade (`grades::power_gain`, ~20 ms per new character, cached per run) computed inside `read_text`;
  2. the store pages' prime reading the whole mods folder again (characters, courts, umpires, texture packs, HD packs) inside `setup`;
  3. the demo's sample re-listing even with no store screen open.
- **Fix:**
  - New start system `start_listing` (`main_menu/setup.rs`) spawns a stepped job on the async pool. Step one reads the mods folder (`mods_screen::Listing::read`), then one character's power gain per step (opening the disc in each step).
  - `await_listing` hands the job to the mode start via the new `hst_play::mode::await_job`. The sliced start (`mode.rs`) waits for awaited jobs the way it waits for preload, so frames keep drawing and the next systems see the cached grades.
  - `prime_mods` primes the store pages from the read listing (`prime_with`) after setup. Without a pool (headless tests) everything runs in place as before.
  - The demo's sample runs only when a store screen is open.
- **After:** no start step over 50 ms.
  - Cold launch: 31–35 frames / 241–257 ms (was 5 frames / 293–315 ms).
  - `--play` return: 35–36 frames / ~230 ms.
  - Real Save-and-Quit-style return: 36 frames / 226 ms.
  - Mods page screenshot before and after is pixel-identical (`context/b1074/mods-before`, `mods-after3`). Menu after return looks right (`context/b1074/real-after/end.png`).
- **Tests:**
  - `hst-play` `mode::await_tests::a_start_waits_for_an_awaited_job` (start holds its next system until the job ends, frames go on).
  - `hst` `main_menu::mods_screen::listing_tests::listing_read_ahead_primes_like_a_refresh` (read-ahead listing primes the same as a refresh).
  - `hst` main_menu: 818 pass. `hst-play` mode: 13 pass.
- **Not verified / not 1:1:**
  - The reported 0.4–0.8 s slice was not reproduced; only the 100–165 ms frames were.
  - Not timed on a phone or in the browser. In the browser the folder read is one job step between frames (~50 ms with 81 mods).
  - The total start time barely changes (~230–260 ms). What changes is that no single frame is held long.
  - Front-end only; no gameplay or sim RNG touched.

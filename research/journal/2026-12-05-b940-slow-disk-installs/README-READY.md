# B940: slow-disk installs freeze the game

State: READY. The person must try this on the Steam Deck, because the freeze itself was not reproduced here.

## Problem

On the Steam Deck, installing the 1.6 GB HD texture pack (4,386 files) to the SD card froze the menu for 46 s, one frame of 46,437 ms.

The cause: the install thread filled the page cache with dirty data much faster than the SD card could write it. The game binary and its log are on the same card, so page faults and log writes queued behind the writeback.

## Reproduction

This machine has no root, so no slow disk could be emulated (no sudo, no delegated cgroup io controller, no dm-delay).

Instead, the new test `slow_disk::tests::install_keeps_unwritten_data_small` (in `crates/hst-base/src/slow_disk.rs`) installs a 128 MB texture pack (128 files of 1 MiB) with `modfs::install_file`. It samples, with the Linux `cachestat` syscall, how much of the staged files is dirty or under writeback.

- On main (111a2cf1), the test failed. Peak unwritten data was 56 MB and 66 MB in two runs. After install finished, 26 MB and 66 MB were still unwritten.
- This machine starts background writeback at 64 MB (`vm.dirty_background_bytes`). A Deck's default (10% of 16 GB) holds about 1.6 GB, which is the whole pack.
- After the fix: peak 1 MB, 0 MB after install, over three runs of about 0.95 s each.
- Captures: `context/b940/before.txt` and `context/b940/after.txt` (scratch, not in git).

## Fix

- New module `crates/hst-base/src/slow_disk.rs`. `Settle` counts an install's written files. Each file starts writeback right away (`sync_file_range` with WRITE). Every 32 MB or 256 files, the install waits for them all with `fdatasync`. It waits once more before the staged mod is moved into place.
- `modfs::install_planned` uses `Settle` for every on-disk unpack. The modstore download zip stream uses it too, with appended chunks and `fdatasync` every 32 MB.
- `idle_io()` puts the calling thread in Linux's idle I/O class (`ioprio_set`, `IOPRIO_CLASS_IDLE`). It is called at the start of the store install thread (`modstore::install`). The test `idle_io_is_this_threads_only` checks that it changes only that thread.

Decisions:

- Waiting every 32 MB, not per file. An `fdatasync` on each of 4,386 files would add a journal commit each on an SD card.
- The final wait means an install is reported done only once its files are on disk.
- Add mod (local zip) gets the flushing but not idle priority (the review counted it outside the brief).
- The lobby's store look-up downloads (`fetch_looks`) also go through the flushing unpack, but they do not get idle priority. They are small and have no upscaled set.

## Not verified / not 1:1

1. The freeze itself is not reproduced. No slow disk was available without root. Needs a try on the Steam Deck: install the HD pack to the SD card, then check that `hst-log.txt` has no slow frame over about 200 ms.
2. Idle I/O priority only takes effect with the BFQ scheduler. On mq-deadline, kyber or none (possibly the Deck's SD card) it does nothing. The 32 MB cap carries the fix there.
3. The whole-zip download path (the zip stream in `modstore.rs`) has no test, since it needs the network. Only the unpack path is tested.
4. Not 1:1: not applicable. The mod store is ours, not the original game's.

# B998 — Mali-G57: device lost at the main menu (fresh descriptor pool refused)

## Report
User log: `context/notes/uploads/20261208-082052-hst-log_1.txt`. Mali-G57, XT2575-1, driver r38p1, Android 16.
The main menu is reached. About 4.9 s in, a gamepad connects, 25 entities and 4 images arrive, then
`Caught DeviceLost error: Unknown Out of memory` and invalid UI buffers follow. The game quits, then panics in
wgpu-hal `swapchain/native.rs:400`: "Trying to destroy a SwapchainAcquireSemaphore that is still in use by a
SurfaceTexture".

No wgpu-hal warning appears in the log. Bevy's default filter is `wgpu=error` on Android, so B973's `warn!` never
showed.

## Cause (suspected, from the code)
B973's `alloc_set` gave up with `DeviceError::OutOfMemory` (which wgpu turns into a lost device) whenever a fresh
pool, or an existing pool holding no sets, refused its first allocation (`ERROR_FRAGMENTED_POOL` /
`ERROR_OUT_OF_POOL_MEMORY`). Pools start at 64 sets and grow to 512. The Mali blob plausibly refuses big pools.
Pool creation failing was also fatal.

The exact Vulkan error on the phone is unknown: nothing was logged at error level.

## Fix (`third_party/wgpu-hal/src/vulkan/descriptor.rs`)
- Fresh pool refused or not created (out-of-memory only): destroy it and retry at half the capacity, down to 1 set
  per pool. Only a refusal at 1 set returns `OutOfMemory`. Bounded: at most 7 tries from 64, 10 from 512.
- After a refusal, the bucket remembers the size (`fresh_pool_cap`, floor 1), so later pools don't start big and
  hit the same refusal again. The cap never grows back.
- An existing empty pool that refuses (e.g. the one made up front when the bind group layout registers, the likely
  first refusal) is withheld whole, and a smaller fresh pool is made. It stays withheld until the bucket goes away.
  `unregister_layout`'s empty check now counts withheld sets. This reverses B973's "refused empty pool withholds
  nothing" rule, on purpose: that pool is the fresh pool in the reported case.
- The up-front pool at `register_layout` is best effort: a failure is logged and the first allocation makes a pool.
- Every refusal and creation failure is logged at error level.
- Pool growth (64..512 doubling) moved out of `create_descriptor_pool` into `Bucket::fresh_pool_limit`, so a
  smaller exact size can be asked for.

`swapchain/native.rs`: on release, an acquire or present semaphore still held by a `SurfaceTexture` (after a device
loss) is logged at error level and leaked, instead of panicking, so the real error isn't masked.

`crates/hst/src/main.rs` is on the task's files but needed no change: Android's default filter already passes
`wgpu_hal` errors.

## Tests and reproduction
3 new unit tests (faked driver) in `descriptor.rs`:
- A refused fresh pool is retried at 32, then 16, and succeeds.
- Pool creation failing is retried down to 8.
- A refusal at every size gives `OutOfMemory` after 64, 32, …, 1 (7 pools, all destroyed, no spin). A later call
  still gets a 1-set pool.

Also: a lost device at pool creation is not retried; a refused empty pool is withheld and a smaller pool made
(B973's test rewritten); B973's "refusing driver" test now expects 2 old pools plus 7 fresh tries.

Before (main's `descriptor.rs` with the new tests): 3 failed with `OutOfMemory`. Capture:
`context/b998/before-main.txt`. After: 9 passed. Capture: `context/b998/after.txt`.

Run as in B973: a scratch copy of wgpu-hal with dev-dependencies stripped and an empty `[workspace]`, workspace
`Cargo.lock` copied in, `cargo test --offline --lib --features vulkan descriptor`. wgpu-hal isn't a workspace
member, so no gate runs these.

Android arm64 release build (the `tools/apk.sh` cargo build for `aarch64-linux-android`): compiles (wgpu-hal rebuilt with the final code, `Finished release` in 1m 53s).

## Reproduced
No. There is no Mali-G57 device here. The unit tests reproduce the suspected mechanism (fresh-pool refusal leads
to `OutOfMemory`), not the phone crash. The person should try the next Android build on that phone.

## Menu GPU cost
Every menu frame in the log spends ~58–62 ms in graph+submit (Phone preset, 67% scale, MSAA 2x): about 15 fps,
GPU-bound. This is not shown to be the cause of the device loss; filed as B999.

## Not verified / not 1:1
- The fix on the real Mali-G57 phone (no device). Whether smaller pools are enough for that driver is unknown.
- That the device loss came from descriptor pools at all. The log names no source. Other out-of-memory paths
  (buffers, textures, the memory allocator) would still be unlogged by this change.
- The exit after a device loss, end to end. Only the two semaphore panics were removed. `free()`'s
  `vkFreeDescriptorSets` panic and any later teardown asserts weren't exercised (needs a lost device).
- A withheld empty pool is never retried, even if its refusal was temporary. The size cap never grows back.
- Not gameplay, so no 1:1 question.

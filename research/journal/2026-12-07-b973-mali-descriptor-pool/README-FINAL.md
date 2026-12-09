# B973 — Android crash on Mali-G57: descriptor pool fragmentation

## Report
User log: `context/notes/uploads/20261207-093338-hst-log.txt`. On a Dimensity 6300 / Mali-G57 (driver r38p1,
Android 16) the render thread panicked at `third_party/wgpu-hal/src/vulkan/descriptor.rs:208`: `unreachable!()` on
`VK_ERROR_FRAGMENTED_POOL` from `vkAllocateDescriptorSets`. It happened right after the loading screen came down at
the main menu, on every launch.

## Cause
wgpu-hal's descriptor allocator keeps one bucket of pools per exact descriptor-count layout and relies on the Vulkan
spec promise that such pools never fragment. This driver breaks that promise, and upstream treats the refusal as
unreachable.

## Fix
New `Bucket::alloc_set` loop: use the first pool with free sets, else create one. On `FRAGMENTED_POOL` or
`OUT_OF_POOL_MEMORY` the pool's free sets move to a new `withheld` count (available = 0, bucket `available_sets`
reduced) and the loop goes on. A refusal from a pool holding no sets can't be fragmentation, so it returns
`DeviceError::OutOfMemory` with nothing withheld; a pool this call created is destroyed again first (spec review:
withholding from an empty pool would have tripped the `unregister_layout` assert later, and dead fresh pools piled up).

Termination: each other refusal zeroes a non-empty pool's available count, so it is never picked again in that call.
Pools are finite, and only one fresh pool is created per call; its refusal ends the call. When every set of a pool has been freed, its withheld sets are
given back (an empty pool can't be fragmented), so pool destruction and the `unregister_layout` "pool is not empty"
assert keep working.

## Tests
5 unit tests in `descriptor.rs` (`tests` module, faked driver): fragmented pool goes to a new pool; out-of-pool-memory
goes to the next existing pool; a driver refusing everything gives OutOfMemory after 3 tries (2 old pools + 1 fresh,
which is destroyed again); a refused empty pool gives OutOfMemory and withholds nothing; other errors are returned
with no retry.

wgpu-hal is not a workspace member and has dev-dependencies, so `cargo test -p wgpu-hal` refuses. They were run in a
scratch copy with dev-deps stripped: `cargo test --lib --features vulkan descriptor`, 5 passed. No gate runs them for the same reason.

Android arm64 release build (`cargo build --release -p hst --example hst --features android,ship --target
aarch64-linux-android`, as `tools/apk.sh` does): compiles, before and after the review fix.

## Reproduced
No. There is no Mali-G57 device here; the crash is only in the user's log. The person should try the next build on
that phone.

## Not verified / not 1:1
- The fix on the real Mali-G57 phone (no device here).
- The withheld-giveback-on-free path is checked by code reading only (`free()` needs a live Vulkan device).
- Not gameplay, so no 1:1 question.

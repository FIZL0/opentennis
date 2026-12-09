use alloc::vec::Vec;
use arrayvec::ArrayVec;
use ash::vk;
use hashbrown::{HashMap, HashSet};

const POOL_MIN_SETS: u32 = 64;
const POOL_MAX_SETS: u32 = 512;

/// The dynamic counts are tracked separately since dynamic textures/buffers
/// have distinct descriptor types compared to their non-dynamic counterparts.
#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub struct DescriptorCounts {
    pub sampler: u32,
    pub sampled_image: u32,
    pub storage_image: u32,
    pub uniform_buffer: u32,
    pub uniform_buffer_dynamic: u32,
    pub storage_buffer: u32,
    pub storage_buffer_dynamic: u32,
    pub acceleration_structure: u32,
}

impl DescriptorCounts {
    fn total(&self) -> u32 {
        self.sampler
            + self.sampled_image
            + self.storage_image
            + self.uniform_buffer
            + self.uniform_buffer_dynamic
            + self.storage_buffer
            + self.storage_buffer_dynamic
            + self.acceleration_structure
    }
}

#[derive(Debug)]
pub struct DescriptorSet {
    raw: vk::DescriptorSet,
    bucket_key: BucketKey,
    pool_index: usize,
}

impl DescriptorSet {
    pub fn raw(&self) -> vk::DescriptorSet {
        self.raw
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct BucketKey {
    counts: DescriptorCounts,
    update_after_bind: bool,
}

struct Pool {
    raw: vk::DescriptorPool,
    capacity: u32,
    available: u32,
    /// HST (B973): free slots taken out of `available` after the driver refused
    /// an allocation from this pool (fragmented / out of pool memory, which the
    /// spec says can't happen here but Mali-G57 r38p1 does). Given back once
    /// every set in the pool has been freed.
    withheld: u32,
}

/// Keeps track of all pools created with this bucket's [`BucketKey`].
#[derive(Default)]
struct Bucket {
    /// We keep track of all descriptor set layouts that might use this bucket.
    /// If the set becomes empty, the bucket is destroyed.
    layouts: HashSet<vk::DescriptorSetLayout>,
    pools: Vec<Pool>,
    available_sets: u32,
    allocated_sets: u32,
    /// HST (B998): fresh pools stay at or below this many sets once the driver
    /// refused a bigger one (`None`: no refusal yet).
    fresh_pool_cap: Option<u32>,
}

impl Bucket {
    fn create_pool(
        &mut self,
        device: &ash::Device,
        key: &BucketKey,
        capacity_hint: u32,
    ) -> Result<(usize, &mut Pool), crate::DeviceError> {
        let index = self.pools.len();
        let pool = create_descriptor_pool(device, key, capacity_hint)?;
        self.available_sets += pool.capacity;
        self.pools.push(pool);
        Ok((index, self.pools.last_mut().unwrap()))
    }

    /// HST (B973, B998): allocate one set from the first pool with room,
    /// creating a pool when none has any. A pool the driver refuses with
    /// `ERROR_FRAGMENTED_POOL` / `ERROR_OUT_OF_POOL_MEMORY` (B1002: or out of
    /// host/device memory, see `is_pool_refusal`) is marked full
    /// (its free sets withheld) and the next one is tried; this includes an
    /// existing pool that holds no sets, which then stays withheld until the
    /// bucket goes away. A fresh pool the driver won't create or refuses is
    /// destroyed and retried at half the capacity, down to one set per pool
    /// (Mali-G57 r38p1 refuses even fresh pools); once that happens, later
    /// pools in this bucket are no bigger than the last one tried. Only a
    /// refusal at one set is `OutOfMemory`. Every refusal is logged at error
    /// level: Bevy's default filter drops wgpu warnings, and an
    /// `OutOfMemory` here becomes a lost device.
    ///
    /// Ends: every refusal of an existing pool empties its `available` (so it
    /// isn't picked again), and each fresh pool is smaller than the one before.
    fn alloc_set(
        &mut self,
        mut create_pool: impl FnMut(u32) -> Result<Pool, crate::DeviceError>,
        mut allocate: impl FnMut(vk::DescriptorPool) -> Result<vk::DescriptorSet, vk::Result>,
        mut destroy_pool: impl FnMut(vk::DescriptorPool),
    ) -> Result<(usize, vk::DescriptorSet), crate::DeviceError> {
        // Prefer older pools for new allocations to prevent fragmentation
        while let Some(pool_index) = self.pools.iter().position(|pool| pool.available != 0) {
            let limit = self.fresh_pool_limit();
            let pool = &mut self.pools[pool_index];
            match allocate(pool.raw) {
                Ok(raw) => {
                    pool.available -= 1;
                    self.available_sets -= 1;
                    self.allocated_sets += 1;
                    return Ok((pool_index, raw));
                }
                Err(err) if is_pool_refusal(err) => {
                    log::error!(
                        "Vulkan descriptor pool ({} sets) refused an allocation with {} free: {err}; marking it full",
                        pool.capacity,
                        pool.available
                    );
                    if pool.available + pool.withheld == pool.capacity {
                        // an empty pool this size is refused: don't make another one
                        self.fresh_pool_cap = Some(limit.min(pool.capacity / 2).max(1));
                    }
                    pool.withheld += pool.available;
                    self.available_sets -= pool.available;
                    pool.available = 0;
                }
                Err(err) => {
                    log::error!("Allocating a Vulkan descriptor set failed: {err}");
                    return Err(map_allocate_err(err));
                }
            }
        }

        let mut capacity = self.fresh_pool_limit();
        loop {
            if capacity == 0 {
                log::error!("Vulkan descriptor pools refused even a one-set pool: out of memory");
                return Err(crate::DeviceError::OutOfMemory);
            }
            let pool = match create_pool(capacity) {
                Ok(pool) => pool,
                Err(err) => {
                    log::error!("Creating a Vulkan descriptor pool of {capacity} sets failed: {err}");
                    if capacity == 1 || !matches!(err, crate::DeviceError::OutOfMemory) {
                        return Err(err);
                    }
                    capacity /= 2;
                    self.fresh_pool_cap = Some(capacity.max(1));
                    continue;
                }
            };
            // the overflow guard in `create_descriptor_pool` may have lowered it
            capacity = capacity.min(pool.capacity);
            match allocate(pool.raw) {
                Ok(raw) => {
                    self.available_sets += pool.capacity - 1;
                    self.allocated_sets += 1;
                    self.pools.push(Pool {
                        available: pool.capacity - 1,
                        ..pool
                    });
                    return Ok((self.pools.len() - 1, raw));
                }
                Err(err) if is_pool_refusal(err) => {
                    log::error!(
                        "Vulkan descriptor pool refused the first allocation of a fresh {capacity}-set pool: {err}"
                    );
                    destroy_pool(pool.raw);
                    capacity /= 2;
                    self.fresh_pool_cap = Some(capacity.max(1));
                }
                Err(err) => {
                    log::error!("Allocating a Vulkan descriptor set from a fresh pool failed: {err}");
                    destroy_pool(pool.raw);
                    return Err(map_allocate_err(err));
                }
            }
        }
    }

    /// HST (B998): the capacity of the next fresh pool: doubling with use,
    /// bounded, and never above a size the driver already refused.
    fn fresh_pool_limit(&self) -> u32 {
        let grown = self
            .allocated_sets
            .clamp(POOL_MIN_SETS, POOL_MAX_SETS)
            .next_power_of_two();
        self.fresh_pool_cap.map_or(grown, |cap| cap.min(grown))
    }
}

pub struct DescriptorAllocator {
    buckets: HashMap<BucketKey, Bucket>,
    max_update_after_bind_descriptors_in_all_pools: u32,
    update_after_bind_descriptors_in_all_pools: u32,
}

impl super::BindGroupLayout {
    fn bucket_key(&self) -> BucketKey {
        let update_after_bind = self.contains_binding_arrays;
        let counts = self.desc_count.clone();
        BucketKey {
            counts,
            update_after_bind,
        }
    }
}

impl DescriptorAllocator {
    pub fn new(max_update_after_bind_descriptors_in_all_pools: u32) -> Self {
        DescriptorAllocator {
            buckets: HashMap::default(),
            max_update_after_bind_descriptors_in_all_pools,
            update_after_bind_descriptors_in_all_pools: 0,
        }
    }

    pub fn register_layout(
        &mut self,
        device: &ash::Device,
        layout: &super::BindGroupLayout,
    ) -> Result<(), crate::DeviceError> {
        let key = layout.bucket_key();
        let bucket = match self.buckets.entry(key) {
            hashbrown::hash_map::Entry::Occupied(occupied_entry) => occupied_entry.into_mut(),
            hashbrown::hash_map::Entry::Vacant(vacant_entry) => {
                let mut bucket = Bucket::default();
                // Create at least 1 pool upfront instead of doing this when
                // creating the first bind group.
                // HST (B998): best effort; if the driver refuses it, the
                // first allocation makes one, retrying smaller pools.
                if let Err(err) = bucket.create_pool(device, vacant_entry.key(), POOL_MIN_SETS) {
                    log::error!("Creating the first Vulkan descriptor pool for a bind group layout failed: {err}");
                }
                vacant_entry.insert(bucket)
            }
        };

        assert!(bucket.layouts.insert(layout.raw));

        Ok(())
    }

    pub fn unregister_layout(&mut self, device: &ash::Device, layout: &super::BindGroupLayout) {
        let key = layout.bucket_key();
        let bucket = self.buckets.get_mut(&key).unwrap();

        assert!(bucket.layouts.remove(&layout.raw));

        if bucket.layouts.is_empty() {
            // Remove the bucket and destroy any remaining pools.
            let bucket = self.buckets.remove(&key).unwrap();
            for pool in bucket.pools {
                // HST (B998): an empty pool the driver refused stays withheld
                assert_eq!(
                    pool.available + pool.withheld, pool.capacity,
                    "pool is not empty, at least one DescriptorSet has not been freed"
                );
                unsafe { device.destroy_descriptor_pool(pool.raw, None) };
            }
        }
    }

    pub unsafe fn alloc(
        &mut self,
        device: &ash::Device,
        layout: &super::BindGroupLayout,
    ) -> Result<DescriptorSet, crate::DeviceError> {
        let update_after_bind = layout.contains_binding_arrays;
        let total_descriptors = layout.desc_count.total();

        if update_after_bind
            && self.max_update_after_bind_descriptors_in_all_pools
                - self.update_after_bind_descriptors_in_all_pools
                < total_descriptors
        {
            // HST (B1002): never a silent OutOfMemory
            log::error!(
                "Vulkan update-after-bind descriptors exhausted ({} of {} used, {total_descriptors} more asked): out of memory",
                self.update_after_bind_descriptors_in_all_pools,
                self.max_update_after_bind_descriptors_in_all_pools
            );
            return Err(crate::DeviceError::OutOfMemory);
        }

        let key = layout.bucket_key();
        let bucket = self.buckets.get_mut(&key).unwrap();

        // HST (B973): upstream treated ERROR_FRAGMENTED_POOL / ERROR_OUT_OF_POOL_MEMORY
        // as unreachable!(); `Bucket::alloc_set` retries from another pool instead.
        let (pool_index, raw) = bucket.alloc_set(
            |capacity_hint| create_descriptor_pool(device, &key, capacity_hint),
            |pool| {
                let vk_info = vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(pool)
                    .set_layouts(core::slice::from_ref(&layout.raw));
                unsafe { device.allocate_descriptor_sets(&vk_info) }.map(|sets| sets[0])
            },
            |pool| unsafe { device.destroy_descriptor_pool(pool, None) },
        )?;

        if update_after_bind {
            self.update_after_bind_descriptors_in_all_pools += total_descriptors;
        }

        Ok(DescriptorSet {
            raw,
            bucket_key: key,
            pool_index,
        })
    }

    pub unsafe fn free(&mut self, device: &ash::Device, set: DescriptorSet) {
        let bucket = self.buckets.get_mut(&set.bucket_key).unwrap();
        let pool = bucket.pools.get_mut(set.pool_index).unwrap();

        let result =
            unsafe { device.free_descriptor_sets(pool.raw, core::slice::from_ref(&set.raw())) };
        if let Err(err) = result {
            // vkFreeDescriptorSets is documented to return:
            // - VK_ERROR_UNKNOWN
            // - VK_ERROR_VALIDATION_FAILED (we shouldn't encounter this one)
            // wgpu-hal doesn't currently report errors in destroy functions.
            // HST (B1002): upstream panicked here, which after a lost device
            // turned recovery (or a clean exit) into a crash. The set is
            // counted as freed: the pool goes with the device anyway.
            log::error!("vkFreeDescriptorSets failed: {err} (device lost?)");
        }

        pool.available += 1;
        bucket.available_sets += 1;
        bucket.allocated_sets -= 1;
        // HST (B973): an empty pool can't be fragmented: give back what was withheld.
        if pool.withheld != 0 && pool.available + pool.withheld == pool.capacity {
            bucket.available_sets += pool.withheld;
            pool.available += pool.withheld;
            pool.withheld = 0;
        }
        if set.bucket_key.update_after_bind {
            self.update_after_bind_descriptors_in_all_pools -= set.bucket_key.counts.total();
        }

        // Do not immediately destroy empty pools since they might have
        // been recently created.
        // Destroy a pool only if it's empty and we have 1/4th its capacity
        // in other pools.
        // Note that this logic will never destroy the last pool.
        let pool = bucket.pools.last().unwrap();
        if pool.available == pool.capacity
            && bucket.available_sets - pool.capacity > pool.capacity / 4
        {
            let pool = bucket.pools.pop().unwrap();
            unsafe { device.destroy_descriptor_pool(pool.raw, None) };
            bucket.available_sets -= pool.capacity;
        }
    }
}

impl Drop for DescriptorAllocator {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            assert!(
                self.buckets.is_empty(),
                "buckets are not empty, at least one BGL has not been unregistered"
            )
        }
    }
}

/// HST (B1002): the results of `vkAllocateDescriptorSets` that mean "this pool
/// can't hold another set": the two pool errors, and out of host or device
/// memory, which is how drivers before VK_KHR_maintenance1 (and any driver
/// short on pool memory) report the same thing. A pool refusing is passed
/// over or retried smaller, whatever the driver.
fn is_pool_refusal(err: vk::Result) -> bool {
    matches!(
        err,
        vk::Result::ERROR_FRAGMENTED_POOL
            | vk::Result::ERROR_OUT_OF_POOL_MEMORY
            | vk::Result::ERROR_OUT_OF_HOST_MEMORY
            | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY
    )
}

/// HST (B1002): any other allocation error, a lost device reported as lost.
fn map_allocate_err(err: vk::Result) -> crate::DeviceError {
    match err {
        vk::Result::ERROR_DEVICE_LOST => crate::DeviceError::Lost,
        other => super::map_host_device_oom_err(other),
    }
}

fn create_descriptor_pool(
    device: &ash::Device,
    key: &BucketKey,
    capacity_hint: u32,
) -> Result<Pool, crate::DeviceError> {
    let counts = &key.counts;

    const NR_OF_DESCRIPTOR_TYPES: usize = 8;

    use vk::DescriptorType as Dt;
    let counts: [_; NR_OF_DESCRIPTOR_TYPES] = [
        (Dt::SAMPLER, counts.sampler),
        (Dt::SAMPLED_IMAGE, counts.sampled_image),
        (Dt::STORAGE_IMAGE, counts.storage_image),
        (Dt::UNIFORM_BUFFER, counts.uniform_buffer),
        (Dt::UNIFORM_BUFFER_DYNAMIC, counts.uniform_buffer_dynamic),
        (Dt::STORAGE_BUFFER, counts.storage_buffer),
        (Dt::STORAGE_BUFFER_DYNAMIC, counts.storage_buffer_dynamic),
        (
            Dt::ACCELERATION_STRUCTURE_KHR,
            counts.acceleration_structure,
        ),
    ];

    // HST (B998): the bounded doubling growth strategy moved to
    // `Bucket::fresh_pool_limit`, so a refused pool can be retried smaller.
    let mut capacity = capacity_hint.max(1);

    // Lower capacity to avoid overflowing `count * capacity` calculations
    // below. The resulting `capacity` might not be a power of 2 but that's
    // ok.
    for (_, count) in counts {
        capacity = (u32::MAX / count.max(1)).min(capacity);
    }

    let pool_sizes = counts
        .into_iter()
        .filter(|&(_, count)| count != 0)
        .map(|(ty, count)| vk::DescriptorPoolSize {
            ty,
            descriptor_count: count * capacity,
        })
        .collect::<ArrayVec<_, NR_OF_DESCRIPTOR_TYPES>>();

    let mut flags = vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET;
    if key.update_after_bind {
        flags |= vk::DescriptorPoolCreateFlags::UPDATE_AFTER_BIND;
    };

    let vk_info = vk::DescriptorPoolCreateInfo::default()
        .flags(flags)
        .max_sets(capacity)
        .pool_sizes(&pool_sizes);

    let raw = unsafe { device.create_descriptor_pool(&vk_info, None) }
        .map_err(super::map_host_device_oom_and_fragmentation_err)?;

    Ok(Pool {
        raw,
        capacity,
        available: capacity,
        withheld: 0,
    })
}

/// HST (B973): the retry in `Bucket::alloc_set`, with the driver faked.
#[cfg(test)]
mod tests {
    use super::*;
    use ash::vk::Handle;

    fn pool(id: u64, capacity: u32) -> Pool {
        Pool {
            raw: vk::DescriptorPool::from_raw(id),
            capacity,
            available: capacity,
            withheld: 0,
        }
    }

    /// A pool with `used` sets already handed out.
    fn used_pool(id: u64, capacity: u32, used: u32) -> Pool {
        Pool {
            available: capacity - used,
            ..pool(id, capacity)
        }
    }

    fn bucket(pools: Vec<Pool>) -> Bucket {
        let available_sets = pools.iter().map(|p| p.available).sum();
        Bucket {
            pools,
            available_sets,
            ..Bucket::default()
        }
    }

    #[test]
    fn fragmented_pool_moves_on_to_a_new_pool() {
        let mut b = bucket(vec![used_pool(1, 64, 10)]);
        let mut created = 0;
        let (index, set) = b
            .alloc_set(
                |_| {
                    created += 1;
                    Ok(pool(2, 64))
                },
                |p| match p.as_raw() {
                    1 => Err(vk::Result::ERROR_FRAGMENTED_POOL),
                    _ => Ok(vk::DescriptorSet::from_raw(7)),
                },
                |_| panic!("nothing to destroy"),
            )
            .unwrap();
        assert_eq!((index, set.as_raw(), created), (1, 7, 1));
        assert_eq!((b.pools[0].available, b.pools[0].withheld), (0, 54));
        assert_eq!((b.available_sets, b.allocated_sets), (63, 1));
    }

    #[test]
    fn out_of_pool_memory_tries_the_next_existing_pool() {
        let mut b = bucket(vec![used_pool(1, 64, 1), pool(2, 64)]);
        let (index, _) = b
            .alloc_set(
                |_| panic!("no new pool needed"),
                |p| match p.as_raw() {
                    1 => Err(vk::Result::ERROR_OUT_OF_POOL_MEMORY),
                    _ => Ok(vk::DescriptorSet::from_raw(7)),
                },
                |_| panic!("nothing to destroy"),
            )
            .unwrap();
        assert_eq!(index, 1);
        assert_eq!(b.available_sets, 63);
    }

    #[test]
    fn refusing_driver_ends_in_out_of_memory() {
        let mut b = bucket(vec![used_pool(1, 64, 5), used_pool(2, 64, 7)]);
        let mut tries = 0;
        let mut destroyed = Vec::new();
        let result = b.alloc_set(
            |capacity| Ok(pool(u64::from(capacity), capacity)),
            |_| {
                tries += 1;
                Err(vk::Result::ERROR_FRAGMENTED_POOL)
            },
            |p| destroyed.push(p.as_raw()),
        );
        assert!(matches!(result, Err(crate::DeviceError::OutOfMemory)));
        // both old pools, then fresh pools of 64 down to 1 (each destroyed again)
        assert_eq!(tries, 2 + 7);
        assert_eq!(destroyed, vec![64, 32, 16, 8, 4, 2, 1]);
        assert_eq!(b.pools.len(), 2);
        assert_eq!((b.pools[0].withheld, b.pools[1].withheld), (59, 57));
        assert_eq!(b.available_sets, 0);
    }

    /// HST (B998): an empty existing pool the driver refuses is withheld whole
    /// and a smaller fresh pool is made; the bucket still unregisters (its
    /// pools count as empty).
    #[test]
    fn refused_empty_pool_is_withheld_and_a_smaller_pool_made() {
        let mut b = bucket(vec![pool(1, 64)]);
        let mut created = Vec::new();
        let (index, _) = b
            .alloc_set(
                |capacity| {
                    created.push(capacity);
                    Ok(pool(2, capacity))
                },
                |p| match p.as_raw() {
                    1 => Err(vk::Result::ERROR_OUT_OF_POOL_MEMORY),
                    _ => Ok(vk::DescriptorSet::from_raw(7)),
                },
                |_| panic!("nothing to destroy"),
            )
            .unwrap();
        assert_eq!((index, created), (1, vec![32]));
        assert_eq!((b.pools[0].available, b.pools[0].withheld), (0, 64));
        assert_eq!(b.available_sets, 31);
        // later fresh pools stay at the size that worked
        b.pools[1].available = 0;
        b.available_sets = 0;
        b.alloc_set(
            |capacity| {
                assert_eq!(capacity, 32);
                Ok(pool(3, capacity))
            },
            |_| Ok(vk::DescriptorSet::from_raw(8)),
            |_| panic!("nothing to destroy"),
        )
        .unwrap();
    }

    /// HST (B1002): a lost device isn't a pool refusal: returned as lost, no retry.
    #[test]
    fn other_errors_are_returned_without_retry() {
        let mut b = bucket(vec![pool(1, 64)]);
        let mut tries = 0;
        let result = b.alloc_set(
            |_| panic!("no new pool"),
            |_| {
                tries += 1;
                Err(vk::Result::ERROR_DEVICE_LOST)
            },
            |_| panic!("nothing to destroy"),
        );
        assert!(matches!(result, Err(crate::DeviceError::Lost)));
        assert_eq!(tries, 1);
    }

    /// HST (B1002): any driver's refusal counts, not only the two pool errors:
    /// drivers without VK_KHR_maintenance1 report an exhausted pool as
    /// out of host or device memory. An existing pool refusing that way is
    /// passed over, a fresh one is retried smaller.
    #[test]
    fn out_of_memory_allocation_is_a_pool_refusal() {
        let mut b = bucket(vec![used_pool(1, 64, 3)]);
        b.allocated_sets = 3;
        let mut created = Vec::new();
        let mut destroyed = Vec::new();
        let (index, set) = b
            .alloc_set(
                |capacity| {
                    created.push(capacity);
                    Ok(pool(100 + u64::from(capacity), capacity))
                },
                |p| match p.as_raw() {
                    1 => Err(vk::Result::ERROR_OUT_OF_DEVICE_MEMORY),
                    164 => Err(vk::Result::ERROR_OUT_OF_HOST_MEMORY),
                    _ => Ok(vk::DescriptorSet::from_raw(7)),
                },
                |p| destroyed.push(p.as_raw()),
            )
            .unwrap();
        assert_eq!((index, set.as_raw()), (1, 7));
        assert_eq!((b.pools[0].available, b.pools[0].withheld), (0, 61));
        assert_eq!(created, vec![64, 32]);
        assert_eq!(destroyed, vec![164]);
        assert_eq!(b.available_sets, 31);
    }

    /// HST (B998): a driver that refuses even a fresh pool of 64 or 32 sets gets
    /// a smaller fresh pool instead of `OutOfMemory` (which wgpu turns into a
    /// lost device).
    #[test]
    fn refused_fresh_pool_retries_with_a_smaller_pool() {
        let mut b = bucket(vec![used_pool(1, 64, 64)]);
        b.allocated_sets = 64;
        let mut created = Vec::new();
        let mut destroyed = Vec::new();
        let (index, set) = b
            .alloc_set(
                |capacity| {
                    created.push(capacity);
                    Ok(pool(100 + u64::from(capacity), capacity))
                },
                |p| match p.as_raw() {
                    1 => panic!("the full pool is not tried"),
                    raw if raw > 116 => Err(vk::Result::ERROR_FRAGMENTED_POOL),
                    _ => Ok(vk::DescriptorSet::from_raw(7)),
                },
                |p| destroyed.push(p.as_raw()),
            )
            .unwrap();
        assert_eq!((index, set.as_raw()), (1, 7));
        assert_eq!(created, vec![64, 32, 16]);
        assert_eq!(destroyed, vec![164, 132]);
        assert_eq!(b.pools.len(), 2);
        assert_eq!((b.available_sets, b.allocated_sets), (15, 65));
    }

    /// HST (B998): creating the pool itself failing is retried smaller too.
    #[test]
    fn failed_pool_creation_retries_with_a_smaller_pool() {
        let mut b = bucket(vec![used_pool(1, 64, 64)]);
        b.allocated_sets = 64;
        let mut created = Vec::new();
        let (index, _) = b
            .alloc_set(
                |capacity| {
                    created.push(capacity);
                    if capacity > 8 {
                        Err(crate::DeviceError::OutOfMemory)
                    } else {
                        Ok(pool(2, capacity))
                    }
                },
                |_| Ok(vk::DescriptorSet::from_raw(7)),
                |_| panic!("nothing to destroy"),
            )
            .unwrap();
        assert_eq!(index, 1);
        assert_eq!(created, vec![64, 32, 16, 8]);
        assert_eq!(b.available_sets, 7);
    }

    /// HST (B998): a refusal at one set per pool is real exhaustion: give up,
    /// no spinning, nothing left behind.
    #[test]
    fn refusal_at_capacity_one_is_out_of_memory() {
        let mut b = bucket(vec![used_pool(1, 64, 64)]);
        b.allocated_sets = 64;
        let mut created = Vec::new();
        let mut destroyed = 0;
        let result = b.alloc_set(
            |capacity| {
                created.push(capacity);
                Ok(pool(2, capacity))
            },
            |_| Err(vk::Result::ERROR_OUT_OF_POOL_MEMORY),
            |_| destroyed += 1,
        );
        assert!(matches!(result, Err(crate::DeviceError::OutOfMemory)));
        assert_eq!(created, vec![64, 32, 16, 8, 4, 2, 1]);
        assert_eq!(destroyed, 7);
        assert_eq!((b.pools.len(), b.available_sets), (1, 0));
        // a later allocation still gets a one-set pool once the driver has room
        let (index, _) = b
            .alloc_set(
                |capacity| {
                    assert_eq!(capacity, 1);
                    Ok(pool(3, capacity))
                },
                |_| Ok(vk::DescriptorSet::from_raw(8)),
                |_| panic!("nothing to destroy"),
            )
            .unwrap();
        assert_eq!(index, 1);
    }

    /// HST (B998): only out-of-memory pool creation is retried smaller.
    #[test]
    fn lost_device_at_pool_creation_is_not_retried() {
        let mut b = bucket(vec![]);
        let mut created = 0;
        let result = b.alloc_set(
            |_| {
                created += 1;
                Err(crate::DeviceError::Lost)
            },
            |_| panic!("no pool to allocate from"),
            |_| panic!("nothing to destroy"),
        );
        assert!(matches!(result, Err(crate::DeviceError::Lost)));
        assert_eq!(created, 1);
    }
}

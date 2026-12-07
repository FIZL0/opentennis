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

    /// HST (B973): allocate one set from the first pool with room, creating a
    /// pool when none has any. A pool the driver refuses with
    /// `ERROR_FRAGMENTED_POOL` / `ERROR_OUT_OF_POOL_MEMORY` is marked full and
    /// the next one is tried. A pool holding no sets can't be fragmented, so its
    /// refusal is real exhaustion: `OutOfMemory`, nothing withheld (a pool
    /// created by this call is destroyed again), so every pool still empties
    /// and unregisters normally. Ends: every other refusal empties a non-empty
    /// pool's `available` (so it isn't picked again), and at most one pool is
    /// created per call.
    fn alloc_set(
        &mut self,
        mut create_pool: impl FnMut(u32) -> Result<Pool, crate::DeviceError>,
        mut allocate: impl FnMut(vk::DescriptorPool) -> Result<vk::DescriptorSet, vk::Result>,
        mut destroy_pool: impl FnMut(vk::DescriptorPool),
    ) -> Result<(usize, vk::DescriptorSet), crate::DeviceError> {
        loop {
            // Prefer older pools for new allocations to prevent fragmentation
            let found = self.pools.iter().position(|pool| pool.available != 0);
            let pool_index = match found {
                Some(index) => index,
                None => {
                    let pool = create_pool(self.allocated_sets)?;
                    self.available_sets += pool.capacity;
                    self.pools.push(pool);
                    self.pools.len() - 1
                }
            };
            let pool = &mut self.pools[pool_index];
            match allocate(pool.raw) {
                Ok(raw) => {
                    pool.available -= 1;
                    self.available_sets -= 1;
                    self.allocated_sets += 1;
                    return Ok((pool_index, raw));
                }
                Err(vk::Result::ERROR_FRAGMENTED_POOL | vk::Result::ERROR_OUT_OF_POOL_MEMORY)
                    if pool.available + pool.withheld == pool.capacity =>
                {
                    if found.is_none() {
                        let pool = self.pools.pop().unwrap();
                        self.available_sets -= pool.available;
                        destroy_pool(pool.raw);
                    }
                    return Err(crate::DeviceError::OutOfMemory);
                }
                Err(vk::Result::ERROR_FRAGMENTED_POOL | vk::Result::ERROR_OUT_OF_POOL_MEMORY) => {
                    log::warn!(
                        "Vulkan descriptor pool refused an allocation with {} free sets; marking it full",
                        pool.available
                    );
                    pool.withheld += pool.available;
                    self.available_sets -= pool.available;
                    pool.available = 0;
                }
                Err(err) => return Err(super::map_host_device_oom_err(err)),
            }
        }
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
                bucket.create_pool(device, vacant_entry.key(), POOL_MIN_SETS)?;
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
                assert_eq!(
                    pool.available, pool.capacity,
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
            // Panic here for now. It might be ok to ignore the error but the
            // proper solution would probably be to lose the device.
            panic!("vkFreeDescriptorSets error: {err}, please report this error");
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

    // bounded doubling growth strategy
    let mut capacity = capacity_hint
        .clamp(POOL_MIN_SETS, POOL_MAX_SETS)
        .next_power_of_two();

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
            |_| Ok(pool(10, 64)),
            |_| {
                tries += 1;
                Err(vk::Result::ERROR_FRAGMENTED_POOL)
            },
            |p| destroyed.push(p.as_raw()),
        );
        assert!(matches!(result, Err(crate::DeviceError::OutOfMemory)));
        // both old pools, then one fresh pool (destroyed again), then give up
        assert_eq!((tries, destroyed), (3, vec![10]));
        assert_eq!(b.pools.len(), 2);
        assert_eq!((b.pools[0].withheld, b.pools[1].withheld), (59, 57));
        assert_eq!(b.available_sets, 0);
    }

    #[test]
    fn refused_empty_pool_is_out_of_memory_and_withholds_nothing() {
        let mut b = bucket(vec![pool(1, 64)]);
        let result = b.alloc_set(
            |_| panic!("no new pool"),
            |_| Err(vk::Result::ERROR_OUT_OF_POOL_MEMORY),
            |_| panic!("an existing pool is not destroyed"),
        );
        assert!(matches!(result, Err(crate::DeviceError::OutOfMemory)));
        // still empty: it can be destroyed / unregistered as usual
        assert_eq!((b.pools[0].available, b.pools[0].withheld), (64, 0));
        assert_eq!(b.available_sets, 64);
    }

    #[test]
    fn other_errors_are_returned_without_retry() {
        let mut b = bucket(vec![pool(1, 64)]);
        let mut tries = 0;
        let result = b.alloc_set(
            |_| panic!("no new pool"),
            |_| {
                tries += 1;
                Err(vk::Result::ERROR_OUT_OF_DEVICE_MEMORY)
            },
            |_| panic!("nothing to destroy"),
        );
        assert!(matches!(result, Err(crate::DeviceError::OutOfMemory)));
        assert_eq!(tries, 1);
    }
}

use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::backend_device::backendDevice;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::Some;

#[test]
fn pinned_ring_slots_hold_zeroed_writable_payload() {
    let Some(b) = backendDevice() else { return };
    let ring = StagingRing::pinned(&b, 2, 64).unwrap();
    assert_eq!((ring.slot_count(), ring.slot_size()), (2, 64));
    let slot = ring.acquire().unwrap();
    assert!(ring.with_payload(slot, | p | p.iter().all(|& v | v == 0)).unwrap());
    ring.with_payload(slot, |p| p[..4].copy_from_slice(&[1, 2, 3, 4])).unwrap();
    assert_eq!(
        ring.with_payload(slot, | p | p[..4].to_vec()).unwrap(), vec![1, 2, 3, 4]
    );
    assert_eq!(StagingRing::pinned(& b, 0, 8).err(), Some(StagingError::InvalidConfig));
}

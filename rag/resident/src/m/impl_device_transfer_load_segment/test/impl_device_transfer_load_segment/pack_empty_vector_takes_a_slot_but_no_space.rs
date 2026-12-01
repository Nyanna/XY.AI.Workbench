use crate::b::binding::Binding;
use crate::a::entry_id::EntryId;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::l::impl_device_transfer_gather::a::pack_error::PackError;
use crate::l::impl_device_transfer_gather::a::packed_run::PackedRun;
use crate::b::region_handle::RegionHandle;
use crate::a::shared_bytes::SharedBytes;
use crate::a::slot_id::SlotId;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::vectors::Vectors;
use crate::d::build_segment::build_segment;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::id_device::idDevice;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::items::items;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::pack::pack;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::region_device::regionDevice;
use std::option::Option::None;

#[test]
fn pack_empty_vector_takes_a_slot_but_no_space() {
    let ring = StagingRing::new(1, 64).unwrap();
    let slot = ring.acquire().unwrap();
    let vectors = Vectors::new(&[(0, 8), (1, 0), (2, 8)]);
    let run = pack(&ring, slot, &items(&[0, 1, 2], &[]), &mut None, &vectors, 16)
        .unwrap();
    assert_eq!(run.entries, vec![idDevice(0), idDevice(1), idDevice(2)]);
    assert_eq!(run.offsets, vec![0, 16, 16]);
    assert_eq!(run.end, 24);
    let segment = build_segment(
        regionDevice(256, 256),
        run.entries,
        &run.stamps,
        &run.offsets,
        run.end,
    );
    assert_eq!(segment.bounds, vec![256, 272, 272, 280]);
    assert_eq!(segment.bindings.len(), 3);
}

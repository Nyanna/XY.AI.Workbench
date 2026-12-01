use crate::b::binding::Binding;
use crate::a::entry_id::EntryId;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::b::region_handle::RegionHandle;
use crate::a::stamp::Stamp;
use crate::d::build_segment::build_segment;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::id_device::idDevice;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::region_device::regionDevice;
use std::option::Option::Some;

#[test]
fn segment_with_equal_bounds_for_empty_slot() {
    let stamps = vec![Some(Stamp(1)), Some(Stamp(2))];
    let segment = build_segment(
        regionDevice(256, 256),
        vec![idDevice(0), idDevice(1)],
        &stamps,
        &[0, 16],
        16,
    );
    assert_eq!(segment.bounds, vec![256, 272, 272]);
    assert_eq!(segment.bindings.len(), 2);
}

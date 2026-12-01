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
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn segment_bounds_and_bindings() {
    let region = regionDevice(512, 256);
    let entries = vec![idDevice(2), idDevice(3), idDevice(4)];
    let stamps = vec![Some(Stamp(7)), None, Some(Stamp(9))];
    let segment = build_segment(region, entries.clone(), &stamps, &[0, 32, 64], 96);
    assert_eq!(segment.region, region);
    assert_eq!(segment.entries, entries);
    assert_eq!(segment.bounds, vec![512, 544, 576, 608]);
    assert_eq!(segment.bounds.len(), segment.entries.len() + 1);
    assert_eq!(segment.bounds[0], region.offset());
    assert_eq!(
        segment.bindings, vec![Binding { entry : idDevice(2), slot : 0, stamp : Stamp(7) },
                               Binding { entry : idDevice(4), slot : 2, stamp : Stamp(9) },]
    );
}

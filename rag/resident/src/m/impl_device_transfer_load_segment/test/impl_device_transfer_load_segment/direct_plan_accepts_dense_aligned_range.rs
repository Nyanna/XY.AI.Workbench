use crate::b::byte_range::ByteRange;
use crate::m::impl_device_transfer_load_segment::a::impl_device_transfer_load_segment_blocking::a::impl_device_transfer_try_direct::a::direct_plan::DirectPlan;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::ids_device::idsDevice;
use crate::m::impl_device_transfer_load_segment::a::impl_device_transfer_load_segment_blocking::a::impl_device_transfer_try_direct::b::plan_direct::plan_direct;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::range::range;

#[test]
fn direct_plan_accepts_dense_aligned_range() {
    let entries = idsDevice(4..12);
    let plan = plan_direct(&[range(4, 8, 256, 8 * 32)], &entries, 16).unwrap();
    assert_eq!(plan.stride, 32);
    assert_eq!(plan.range.offset, 256);
}

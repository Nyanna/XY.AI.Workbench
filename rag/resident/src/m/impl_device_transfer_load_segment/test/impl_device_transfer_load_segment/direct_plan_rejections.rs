use crate::b::byte_range::ByteRange;
use crate::m::impl_device_transfer_load_segment::a::impl_device_transfer_load_segment_blocking::a::impl_device_transfer_try_direct::a::direct_plan::DirectPlan;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::ids_device::idsDevice;
use crate::m::impl_device_transfer_load_segment::a::impl_device_transfer_load_segment_blocking::a::impl_device_transfer_try_direct::b::plan_direct::plan_direct;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::range::range;

#[test]
fn direct_plan_rejections() {
    let entries = idsDevice(4..12);
    let good = range(4, 8, 256, 256);
    assert!(plan_direct(& [good], & entries, 16).is_some());
    assert!(plan_direct(& [], & entries, 16).is_none());
    assert!(plan_direct(& [good, good], & entries, 16).is_none());
    assert!(plan_direct(& [range(5, 8, 256, 256)], & entries, 16).is_none());
    assert!(plan_direct(& [range(4, 9, 256, 288)], & entries, 16).is_none());
    assert!(plan_direct(& [range(4, 7, 256, 224)], & entries, 16).is_none());
    assert!(plan_direct(& [range(4, 8, 256, 0)], & entries, 16).is_none());
    assert!(plan_direct(& [range(4, 0, 256, 256)], & idsDevice(4..4), 16).is_none());
    assert!(plan_direct(& [range(4, 8, 256, 255)], & entries, 16).is_none());
    assert!(plan_direct(& [range(4, 8, 250, 256)], & entries, 16).is_none());
    assert!(plan_direct(& [range(4, 8, 256, 8 * 24)], & entries, 16).is_none());
    assert!(plan_direct(& [range(4, 8, 250, 8 * 24)], & entries, 2).is_some());
    assert!(plan_direct(& [good], & [], 16).is_none());
}

use crate::a::addr::Addr;
use crate::f::entry_address::EntryAddress;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::slot_bytes_address::SLOT_BYTESAddress;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::entry_at_address::entry_atAddress;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn entry_range_and_slot_at() {
    let e = entry_atAddress(1, 1000, 3);
    assert_eq!(e.range(), 1000..1000 + 3 * SLOT_BYTESAddress);
    assert_eq!(e.slot_at(999), None);
    assert_eq!(e.slot_at(1000), Some(SlotKernel(0)));
    assert_eq!(e.slot_at(1000 + SLOT_BYTESAddress - 1), Some(SlotKernel(0)));
    assert_eq!(e.slot_at(1000 + SLOT_BYTESAddress), Some(SlotKernel(1)));
    assert_eq!(e.slot_at(1000 + 3 * SLOT_BYTESAddress), None);
    assert_eq!(e.id(), SegmentId(1));
    assert_eq!(e.device_base(), Addr(1000));
}

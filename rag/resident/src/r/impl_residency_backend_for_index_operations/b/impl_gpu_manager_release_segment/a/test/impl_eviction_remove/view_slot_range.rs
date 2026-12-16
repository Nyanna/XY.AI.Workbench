use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::view_slot::viewSlot;
use std::result::Result::Err;

#[test]
fn view_slot_range() {
    let v = viewSlot(3, 4096);
    assert_eq!(v.slot_range(SlotKernel(0)).unwrap(), 0..512);
    assert_eq!(v.slot_range(SlotKernel(2)).unwrap(), 1024..1536);
    assert_eq!(
        v.slot_range(SlotKernel(3)), Err(SlotError::SlotOutOfRange { slot : 3, count : 3 })
    );
}

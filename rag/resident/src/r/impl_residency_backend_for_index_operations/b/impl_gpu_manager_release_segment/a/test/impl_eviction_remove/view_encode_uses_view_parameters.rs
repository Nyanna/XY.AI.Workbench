use crate::a::mask_value::MASK_VALUE;
use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::view_slot::viewSlot;
use std::ops::Index;

#[test]
fn view_encode_uses_view_parameters() {
    let v = viewSlot(1, 512);
    let bytes = v.encode_slot(1, &[1.0, 2.0, 3.0, 4.0]).unwrap();
    assert_eq!(bytes.len() as u32, v.slot_bytes());
    assert_eq!(& bytes[..4], & 1.0f32.to_le_bytes());
    assert_eq!(& bytes[16..20], & MASK_VALUE.to_le_bytes());
}

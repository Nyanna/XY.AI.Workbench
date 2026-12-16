use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_hit::DirHit;
use crate::f::segment_binding::SegmentBinding;
use crate::a::segment_id::SegmentId;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use std::ops::Index;

pub(crate) fn invalidate(dir: &DirHit, id: u64, slot: u32) {
    dir.0[&SegmentId(id)].states.invalidate(SlotKernel(slot)).unwrap();
}

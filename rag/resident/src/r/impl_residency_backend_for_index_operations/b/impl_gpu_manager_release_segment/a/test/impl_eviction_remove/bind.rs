use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_hit::DirHit;
use crate::b::entry_ref::EntryRef;
use crate::f::segment_binding::SegmentBinding;
use crate::a::segment_id::SegmentId;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use std::ops::Index;

pub(crate) fn bind(dir: &DirHit, id: u64, slot: u32, e: EntryRef, valid: bool) {
    let binding = &dir.0[&SegmentId(id)];
    binding.assignment.bind(SlotKernel(slot), e).unwrap();
    if valid {
        binding.states.set_filled(SlotKernel(slot), 1).unwrap();
    }
}

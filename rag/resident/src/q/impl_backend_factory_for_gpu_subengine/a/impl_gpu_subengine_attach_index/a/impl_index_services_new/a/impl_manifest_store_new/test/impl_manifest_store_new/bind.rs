#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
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

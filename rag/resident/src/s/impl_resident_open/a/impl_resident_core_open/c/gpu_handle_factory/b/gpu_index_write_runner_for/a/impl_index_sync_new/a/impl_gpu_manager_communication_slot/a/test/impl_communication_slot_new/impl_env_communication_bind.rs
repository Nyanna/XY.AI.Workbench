#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::dir_communication::DirCommunication;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::f::segment_binding::SegmentBinding;
use crate::a::segment_id::SegmentId;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::a::slot_states::SlotStates;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::entry_communication::entryCommunication;
use std::ops::Index;

impl EnvCommunication {
    pub(crate) fn bind(&self, seg: u64, slot: u32, entry_id: u64, valid: bool) {
        let binding = &self.dir.0[&SegmentId(seg)];
        binding.assignment.bind(SlotKernel(slot), entryCommunication(entry_id)).unwrap();
        if valid {
            binding.states.set_filled(SlotKernel(slot), 1).unwrap();
        }
        self.residency
            .lock()
            .unwrap()
            .insert(
                EntryId(entry_id),
                SlotRef {
                    segment: SegmentId(seg),
                    slot: SlotKernel(slot),
                },
                Stamp(1),
            );
    }
}

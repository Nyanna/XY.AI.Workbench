#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::held::Held;
use crate::j::mapping_snapshot::MappingSnapshot;
use crate::k::mapping_source::MappingSource;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::mock_mapping::MockMapping;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::reclaimed::RECLAIMED;
use crate::a::structure_hold::StructureHold;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::note::note;
use std::boxed::Box;
use std::clone::Clone;
use std::sync::Arc;

impl MappingSource for MockMapping {
    fn lock_structure(&self) -> Box<dyn StructureHold + '_> {
        note(&self.log, "lock_structure");
        Box::new(Held(Arc::clone(&self.log)))
    }

    fn reclaim_deferred(&self) -> usize {
        note(&self.log, "reclaim");
        RECLAIMED
    }

    fn snapshot(&self) -> MappingSnapshot {
        note(&self.log, "snapshot");
        self.snap.lock().unwrap().clone()
    }
}

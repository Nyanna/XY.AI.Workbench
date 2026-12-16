use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::held::Held;
use crate::j::mapping_snapshot::MappingSnapshot;
use crate::k::mapping_source::MappingSource;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_mapping::MockMapping;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::reclaimed::RECLAIMED;
use crate::a::structure_hold::StructureHold;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::note::note;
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

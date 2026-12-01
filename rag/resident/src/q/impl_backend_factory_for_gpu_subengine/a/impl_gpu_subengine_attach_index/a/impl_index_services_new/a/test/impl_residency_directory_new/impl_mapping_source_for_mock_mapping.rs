#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::held::Held;
use crate::j::mapping_snapshot::MappingSnapshot;
use crate::k::mapping_source::MappingSource;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::mock_mapping::MockMapping;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::reclaimed::RECLAIMED;
use crate::a::structure_hold::StructureHold;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::note::note;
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

use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::m::manager_mapping_source::ManagerMappingSource;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::j::mapping_snapshot::MappingSnapshot;
use crate::k::mapping_source::MappingSource;
use crate::j::state_state::StateState;
use crate::a::structure_guard::StructureGuard;
use crate::a::structure_hold::StructureHold;
use crate::a::structure_lock::StructureLock;
use crate::a::lock::lock;
use std::boxed::Box;
use std::clone::Clone;
use std::sync::Arc;

impl MappingSource for ManagerMappingSource {
    fn lock_structure(&self) -> Box<dyn StructureHold + '_> {
        Box::new(self.inner.services.structure_lock().lock())
    }

    fn reclaim_deferred(&self) -> usize {
        self.inner.reclaim_deferred()
    }

    fn snapshot(&self) -> MappingSnapshot {
        let previous = lock(&self.inner.state).previous_manifest.clone();
        MappingSnapshot {
            current: Arc::new(self.inner.services.manifests().current()),
            previous,
        }
    }
}

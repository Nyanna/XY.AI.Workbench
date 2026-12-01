use crate::i::eviction::Eviction;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::k::index_services::IndexServices;
use crate::h::index_shared::IndexShared;
use crate::j::manifest_store::ManifestStore;
use crate::h::mapping_store::MappingStore;
use crate::d::residency_directory::ResidencyDirectory;
use crate::a::store_config::StoreConfig;
use crate::a::structure_lock::StructureLock;
use crate::d::update_queue::UpdateQueue;
use std::default::Default;
use std::sync::Arc;
use std::sync::Mutex;

impl IndexServices {
    pub(crate) fn new(
        ordinal: u32,
        backend: Arc<dyn GpuBackendBackend>,
        shared: Arc<IndexShared>,
        store: Arc<MappingStore>,
        eviction: Arc<Eviction>,
    ) -> IndexServices {
        IndexServices {
            ordinal,
            backend,
            shared,
            store,
            manifests: Arc::new(ManifestStore::new(StoreConfig::default())),
            eviction,
            updates: Arc::new(UpdateQueue::new()),
            residency: Arc::new(Mutex::new(ResidencyDirectory::new())),
            structure: Arc::new(StructureLock::new()),
        }
    }
}

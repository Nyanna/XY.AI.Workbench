use crate::i::eviction::Eviction;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::h::index_shared::IndexShared;
use crate::j::manifest_store::ManifestStore;
use crate::h::mapping_store::MappingStore;
use crate::d::residency_directory::ResidencyDirectory;
use crate::a::structure_lock::StructureLock;
use crate::d::update_queue::UpdateQueue;
use std::sync::Arc;
use std::sync::Mutex;

/// The `GpuServices` of one attached index.
pub(crate) struct IndexServices {
    pub(crate) ordinal: u32,
    pub(crate) backend: Arc<dyn GpuBackendBackend>,
    pub(crate) shared: Arc<IndexShared>,
    pub(crate) store: Arc<MappingStore>,
    pub(crate) manifests: Arc<ManifestStore>,
    pub(crate) eviction: Arc<Eviction>,
    pub(crate) updates: Arc<UpdateQueue>,
    pub(crate) residency: Arc<Mutex<ResidencyDirectory>>,
    pub(crate) structure: Arc<StructureLock>,
}

use crate::g::allocator_set::AllocatorSet;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::d_type_d::DTypeD;
use crate::i::eviction::Eviction;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::f::gpu_error::GpuError;
use crate::m::gpu_manager::GpuManager;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
use crate::n::index_operations::IndexOperations;
use crate::k::index_services::IndexServices;
use crate::h::index_shared::IndexShared;
use crate::b::index_spec::IndexSpec;
use crate::h::loaded_queue::LoadedQueue;
use crate::g::managed_index::ManagedIndex;
use crate::h::mapping_store::MappingStore;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::a::slot_class::SlotClass;
use crate::g::table_swap::TableSwap;
use crate::a::tier_budget::TierBudget;
use crate::j::vram_manager::VramManager;
use crate::a::lock::lock;
use crate::f::gpu_error::GpuError::AlreadyAttached;
use crate::f::gpu_error::GpuError::IndexMemory as GpuErrorIndexMemory;
use crate::f::gpu_error::GpuError::InvalidConfig;
use crate::a::resource_kind::ResourceKind::Index;
use std::clone::Clone;
use std::cmp::Ord;
use std::default::Default;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;

impl GpuSubengine {
    /// Builds the memory manager and the coordinator of an index. Loads nothing.
    pub(crate) fn attach_index(
        &self,
        index: IndexId,
        manager: Arc<IndexManager>,
        spec: IndexSpec,
    ) -> Result<Arc<IndexMemory>, GpuError> {
        if !self.offers.contains(&Index) {
            return Err(
                InvalidConfig(
                    "the sub-engine does not offer indexes".to_string(),
                ),
            );
        }
        if !self.vram.arenas_ready() {
            return Err(
                InvalidConfig("the VRAM arenas are not reserved".to_string()),
            );
        }
        if lock(&self.indexes).contains_key(&index) {
            return Err(AlreadyAttached(index));
        }
        let shared = self.index_shared()?;
        let store = Arc::new(MappingStore::new());
        let eviction = Arc::new(
            Eviction::new(
                index.clone(),
                Arc::clone(shared.swap()),
                Arc::clone(&store),
                Arc::clone(shared.allocators()),
                TierBudget::for_vram(
                    &self.cfg.arenas,
                    self.cfg.generations.max(1),
                    self.cfg.headroom,
                ),
                TierBudget::default(),
            ),
        );
        let services = IndexServices::new(
            self.info.ordinal,
            Arc::clone(&self.backend),
            shared,
            store,
            eviction,
        );
        let queue = LoadedQueue::default();
        let gpu = Arc::new(
            GpuManager::new(
                    Arc::new(services),
                    Arc::new(ManagedIndex::new(Arc::clone(&manager))),
                    Arc::clone(&self.shared.resolver),
                    self.shared.cell_selector.clone(),
                    queue.clone(),
                    GpuManagerConfig {
                        class: spec.class,
                        dim: spec.dim,
                        dtype: spec.dtype,
                        segment_bytes: spec.segment_bytes,
                    },
                )
                .map_err(GpuErrorIndexMemory)?,
        );
        let ops = Arc::new(IndexOperations::new(manager, Arc::clone(&gpu), queue));
        let memory = Arc::new(IndexMemory { gpu, ops });
        let mut indexes = lock(&self.indexes);
        if indexes.contains_key(&index) {
            return Err(AlreadyAttached(index));
        }
        indexes.insert(index, Arc::clone(&memory));
        Ok(memory)
    }
}

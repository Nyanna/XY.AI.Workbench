use crate::g::allocator_set::AllocatorSet;
use crate::i::eviction::Eviction;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::k::index_services::IndexServices;
use crate::h::index_shared::IndexShared;
use crate::h::mapping_store::MappingStore;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::rig_index::RigIndex;
use crate::g::table_swap::TableSwap;
use crate::a::tier_budget::TierBudget;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;

pub(crate) fn services(rig: &RigIndex, ordinal: u32, label: &str) -> IndexServices {
    let store = Arc::new(MappingStore::new());
    let eviction = Arc::new(
        Eviction::new(
            label,
            Arc::clone(rig.shared.swap()),
            Arc::clone(&store),
            Arc::clone(rig.shared.allocators()),
            TierBudget::default(),
            TierBudget::default(),
        ),
    );
    IndexServices::new(
        ordinal,
        Arc::clone(&rig.backend) as Arc<dyn GpuBackendBackend>,
        Arc::clone(&rig.shared),
        store,
        eviction,
    )
}

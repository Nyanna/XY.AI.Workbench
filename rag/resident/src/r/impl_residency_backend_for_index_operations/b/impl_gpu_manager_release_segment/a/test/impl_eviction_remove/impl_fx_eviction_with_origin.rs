use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::counting_sink::CountingSink;
use crate::i::eviction::Eviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::host_root_slot::HostRootSlot;
use crate::a::mib_arenas::MIBArenas;
use crate::h::mapping_store::MappingStore;
use crate::a::root_slot::RootSlot;
use crate::c::table_sink::TableSink;
use crate::g::table_swap::TableSwap;
use crate::a::tier_budget::TierBudget;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::make_allocators::make_allocators;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::make_table_allocator::make_table_allocator;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::atomic::AtomicI64;
use std::time::Instant;

impl FxEviction {
    pub(crate) fn with_origin(t0: Instant) -> FxEviction {
        let sink = Arc::new(CountingSink {
            remaining: AtomicI64::new(i64::MAX),
        });
        let swap = Arc::new(
            TableSwap::new(
                make_table_allocator(64 * MIBArenas),
                Arc::clone(&sink) as Arc<dyn TableSink>,
                Arc::new(HostRootSlot::new()) as Arc<dyn RootSlot>,
            ),
        );
        let store = Arc::new(MappingStore::new());
        let allocators = make_allocators(64 * MIBArenas);
        let ev = Eviction::new(
            "idx",
            Arc::clone(&swap),
            Arc::clone(&store),
            Arc::clone(&allocators),
            TierBudget::new(1000, 0, 0),
            TierBudget::new(1000, 0, 0),
        );
        FxEviction {
            ev,
            swap,
            store,
            allocators,
            sink,
            t0,
        }
    }
}

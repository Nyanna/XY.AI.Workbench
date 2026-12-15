use crate::g::allocator_set::AllocatorSet;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::counting_sink::CountingSink;
use crate::i::eviction::Eviction;
use crate::h::mapping_store::MappingStore;
use crate::g::table_swap::TableSwap;
use std::sync::Arc;
use std::time::Instant;

pub(crate) struct FxEviction {
    pub(crate) ev: Eviction,
    pub(crate) swap: Arc<TableSwap>,
    pub(crate) store: Arc<MappingStore>,
    pub(crate) allocators: Arc<AllocatorSet>,
    pub(crate) sink: Arc<CountingSink>,
    pub(crate) t0: Instant,
}

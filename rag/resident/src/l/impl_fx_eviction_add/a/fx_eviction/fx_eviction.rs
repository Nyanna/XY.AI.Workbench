use crate::g::allocator_set::AllocatorSet;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::a::counting_sink::CountingSink;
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

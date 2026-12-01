use crate::g::allocator_set::AllocatorSet;
use crate::a::index_id::IndexId;
use crate::h::mapping_store::MappingStore;
use crate::e::state_eviction::StateEviction;
use crate::g::table_swap::TableSwap;
use std::sync::Arc;
use std::sync::Mutex;

/// Tracks mirrors and evicts them by idle time, pressure and space need.
pub(crate) struct Eviction {
    pub(crate) index: IndexId,
    pub(crate) swap: Arc<TableSwap>,
    pub(crate) store: Arc<MappingStore>,
    pub(crate) allocators: Arc<AllocatorSet>,
    pub(crate) evict_lock: Mutex<()>,
    pub(crate) state: Mutex<StateEviction>,
}

#[cfg(test)]
#[path = "test/eviction.rs"]
mod tests;

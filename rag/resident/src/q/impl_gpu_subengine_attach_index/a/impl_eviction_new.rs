use crate::g::allocator_set::AllocatorSet;
use crate::c::deferred_eviction::DeferredEviction;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::a::eviction_policy::EvictionPolicy;
use crate::a::index_id::IndexId;
use crate::h::mapping_store::MappingStore;
use crate::e::state_eviction::StateEviction;
use crate::g::table_swap::TableSwap;
use crate::a::tier_budget::TierBudget;
use crate::d::tracked::Tracked;
use std::collections::HashMap;
use std::convert::Into;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl Eviction {
    pub(crate) fn new(
        index: impl Into<IndexId>,
        swap: Arc<TableSwap>,
        store: Arc<MappingStore>,
        allocators: Arc<AllocatorSet>,
        vram: TierBudget,
        ram: TierBudget,
    ) -> Eviction {
        Eviction {
            index: index.into(),
            swap,
            store,
            allocators,
            evict_lock: Mutex::new(()),
            state: Mutex::new(StateEviction {
                entries: HashMap::new(),
                floors: [0.0; 2],
                policies: [EvictionPolicy::vram(), EvictionPolicy::ram()],
                budgets: [vram, ram],
                deferred: Vec::new(),
            }),
        }
    }
}

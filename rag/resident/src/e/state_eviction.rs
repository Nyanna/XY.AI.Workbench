use crate::c::deferred_eviction::DeferredEviction;
use crate::a::evict_key::EvictKey;
use crate::a::eviction_policy::EvictionPolicy;
use crate::a::tier_budget::TierBudget;
use crate::d::tracked::Tracked;
use std::collections::HashMap;
use std::vec::Vec;

pub(crate) struct StateEviction {
    pub(crate) entries: HashMap<EvictKey, Tracked>,
    pub(crate) floors: [f64; 2],
    pub(crate) policies: [EvictionPolicy; 2],
    pub(crate) budgets: [TierBudget; 2],
    pub(crate) deferred: Vec<DeferredEviction>,
}

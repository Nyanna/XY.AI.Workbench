use crate::a::evict_key::EvictKey;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::d::tracked::Tracked;
use std::cmp::Ord;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

impl StateEviction {
    /// Eligible entries of `tier` as `(key, bytes)` in victim order.
    pub(crate) fn victims(&self, tier: TierEviction) -> Vec<(EvictKey, u64)> {
        let mut list: Vec<(&EvictKey, &Tracked)> = self
            .entries
            .iter()
            .filter(|(_, t)| t.eligible(tier))
            .collect();
        list.sort_by(|(ka, a), (kb, b)| {
            a.priority
                .total_cmp(&b.priority)
                .then(a.last_used.cmp(&b.last_used))
                .then(ka.cmp(kb))
        });
        list.into_iter().map(|(k, t)| (*k, t.spec.size)).collect()
    }
}

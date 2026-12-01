use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;

impl Eviction {
    pub(crate) fn len_tier(&self, tier: TierEviction) -> usize {
        lock(&self.state).entries.values().filter(|t| t.spec.tier == tier).count()
    }
}

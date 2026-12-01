use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;
use std::option::Option::None;
use std::option::Option::Some;
use std::time::Instant;

impl Eviction {
    pub(crate) fn touch(&self, key: EvictKey, now: Instant) -> bool {
        let mut st = lock(&self.state);
        let floors = st.floors;
        match st.entries.get_mut(&key) {
            Some(t) => {
                t.hits = t.hits.saturating_add(1);
                t.last_used = now;
                t.reprioritize(floors[t.spec.tier.index()]);
                true
            }
            None => false,
        }
    }
}

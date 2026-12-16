use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::a::pin_count::PinCount;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;
use std::clone::Clone;
use std::time::Instant;

impl Eviction {
    pub(crate) fn track(&self, key: EvictKey, spec: TrackSpec, now: Instant) {
        let mut spec = spec;
        if !spec.reload_cost.is_finite() || spec.reload_cost < 0.0 {
            spec.reload_cost = 0.0;
        }
        let mut st = lock(&self.state);
        let pins = st.entries.get(&key).map(|t| t.pins.clone()).unwrap_or_default();
        let mut tracked = Tracked {
            spec,
            hits: 1,
            last_used: now,
            priority: 0.0,
            pins,
        };
        tracked.reprioritize(st.floors[spec.tier.index()]);
        st.entries.insert(key, tracked);
    }
}

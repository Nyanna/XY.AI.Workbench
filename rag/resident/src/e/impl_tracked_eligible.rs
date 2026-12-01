use crate::a::pin_count::PinCount;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::d::tracked::Tracked;
use std::cmp::PartialEq;

impl Tracked {
    pub(crate) fn eligible(&self, tier: TierEviction) -> bool {
        self.spec.tier == tier && !self.spec.summary && self.pins.is_unpinned()
    }
}

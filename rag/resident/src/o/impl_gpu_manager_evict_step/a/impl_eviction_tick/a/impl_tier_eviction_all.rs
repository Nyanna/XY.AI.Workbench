use crate::a::tier_eviction::TierEviction;

impl TierEviction {
    pub(crate) const ALL: [TierEviction; 2] = [Vram, Ram];
}

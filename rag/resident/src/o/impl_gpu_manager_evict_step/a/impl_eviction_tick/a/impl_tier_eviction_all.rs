use crate::a::tier_eviction::TierEviction;
use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;

impl TierEviction {
    pub(crate) const ALL: [TierEviction; 2] = [Vram, Ram];
}

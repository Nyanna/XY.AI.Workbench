use crate::a::eviction_policy::EvictionPolicy;
use crate::a::tier_eviction::TierEviction;

impl EvictionPolicy {
    pub(crate) fn default_for(tier: TierEviction) -> Self {
        match tier {
            TierEviction::Vram => Self::vram(),
            TierEviction::Ram => Self::ram(),
        }
    }
}

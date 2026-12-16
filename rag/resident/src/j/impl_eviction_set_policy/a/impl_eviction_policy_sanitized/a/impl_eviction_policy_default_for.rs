use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;
use crate::a::eviction_policy::EvictionPolicy;
use crate::a::tier_eviction::TierEviction;

impl EvictionPolicy {
    pub(crate) fn default_for(tier: TierEviction) -> Self {
        match tier {
            Vram => Self::vram(),
            Ram => Self::ram(),
        }
    }
}

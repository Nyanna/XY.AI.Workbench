use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;
use crate::a::tier_eviction::TierEviction;

impl TierEviction {
    pub(crate) fn index(self) -> usize {
        match self {
            Vram => 0,
            Ram => 1,
        }
    }
}

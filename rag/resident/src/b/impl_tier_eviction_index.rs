use crate::a::tier_eviction::TierEviction;

impl TierEviction {
    pub(crate) fn index(self) -> usize {
        match self {
            TierEviction::Vram => 0,
            TierEviction::Ram => 1,
        }
    }
}

use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::e::state_eviction::StateEviction;
use crate::a::tier_eviction::TierEviction;
use crate::a::lock::lock;
use std::default::Default;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::evict_reason::EvictReason::SpaceNeed;
use crate::a::eviction_error::EvictionError::Exhausted;

impl Eviction {
    pub(crate) fn make_room(
        &self,
        tier: TierEviction,
        need: u64,
    ) -> Result<EvictionOutcome, EvictionError> {
        let _serial = lock(&self.evict_lock);
        let plan = {
            let st = lock(&self.state);
            let free = st.usable(tier).saturating_sub(st.occupancy(tier));
            if need <= free {
                return Ok(EvictionOutcome::default());
            }
            let shortfall = need - free;
            let mut gathered = 0u64;
            let mut keys = Vec::new();
            for (key, bytes) in st.victims(tier) {
                if gathered >= shortfall {
                    break;
                }
                keys.push(key);
                gathered = gathered.saturating_add(bytes);
            }
            if gathered < shortfall {
                return Err(Exhausted {
                    requested: need,
                    available: free.saturating_add(gathered),
                });
            }
            keys
        };
        Ok(self.run(tier, plan, SpaceNeed))
    }
}

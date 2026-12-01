use crate::a::eviction_policy::EvictionPolicy;
use std::time::Duration;

impl EvictionPolicy {
    pub(crate) fn vram() -> Self {
        EvictionPolicy {
            high: 0.90,
            low: 0.75,
            idle: Duration::from_secs(600),
        }
    }
}

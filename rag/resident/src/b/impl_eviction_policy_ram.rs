use crate::a::eviction_policy::EvictionPolicy;
use std::time::Duration;

impl EvictionPolicy {
    pub(crate) fn ram() -> Self {
        EvictionPolicy {
            high: 0.85,
            low: 0.70,
            idle: Duration::from_secs(60),
        }
    }
}

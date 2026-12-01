use crate::a::eviction_policy::EvictionPolicy;
use crate::a::tier_eviction::TierEviction;

impl EvictionPolicy {
    /// Replaces non-finite marks by the tier default, clamps `high` to `[0, 1]`
    /// and `low` to `[0, high]`.
    pub(crate) fn sanitized(self, tier: TierEviction) -> Self {
        let default = Self::default_for(tier);
        let high = if self.high.is_finite() { self.high } else { default.high }
            .clamp(0.0, 1.0);
        let low = if self.low.is_finite() { self.low } else { default.low }
            .clamp(0.0, high);
        EvictionPolicy {
            high,
            low,
            idle: self.idle,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_eviction_policy_sanitized.rs"]
mod tests;

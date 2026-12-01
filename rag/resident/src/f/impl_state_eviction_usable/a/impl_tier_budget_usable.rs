use crate::a::tier_budget::TierBudget;

impl TierBudget {
    pub(crate) fn usable(&self) -> u64 {
        self.total.saturating_sub(self.reserve).saturating_sub(self.headroom)
    }
}

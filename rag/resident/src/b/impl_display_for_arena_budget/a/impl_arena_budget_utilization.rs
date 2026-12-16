use crate::a::arena_budget::ArenaBudget;

impl ArenaBudget {
    /// Share of the capacity held by live and deferred segments, in 0.0..=1.0.
    pub(crate) fn utilization(&self) -> f64 {
        if self.capacity == 0 {
            return 0.0;
        }
        let used = self.live.saturating_add(self.deferred);
        (used as f64 / self.capacity as f64).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
#[path = "test/impl_arena_budget_utilization.rs"]
mod tests;

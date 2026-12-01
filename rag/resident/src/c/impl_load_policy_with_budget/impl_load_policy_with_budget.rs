use crate::a::budget::Budget;
use crate::a::load_policy::LoadPolicy;
use crate::c::impl_load_policy_with_budget::a::segment_bytes_for_budget::segment_bytes_for_budget;

impl LoadPolicy {
    pub(crate) fn with_budget(self, budget: &Budget) -> Self {
        self.with_segment_bytes(segment_bytes_for_budget(budget.usable()))
    }
}

#[cfg(test)]
#[path = "test/impl_load_policy_with_budget.rs"]
mod tests;

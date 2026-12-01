use crate::a::replacement_budget::ReplacementBudget;
use std::option::Option;

impl ReplacementBudget {
    pub(crate) fn swap_need(&self, incoming: u64) -> Option<u64> {
        self.live_bytes.checked_add(incoming)
    }
}

#[cfg(test)]
#[path = "test/impl_replacement_budget_swap_need.rs"]
mod tests;

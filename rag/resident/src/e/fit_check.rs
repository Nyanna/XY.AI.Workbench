use crate::b::arena_capacities::ArenaCapacities;
use crate::a::budget_error::BudgetError;
use crate::b::check_fit::check_fit;
use std::result::Result;

/// Passes iff `device_need <= free.saturating_sub(headroom)`.
pub(crate) fn fit_check(caps: &ArenaCapacities, free: u64, headroom: u64) -> Result<(), BudgetError> {
    check_fit(caps.device_need(), free, headroom)
}

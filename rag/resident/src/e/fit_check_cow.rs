use crate::b::arena_capacities::ArenaCapacities;
use crate::a::budget_error::BudgetError;
use crate::b::check_fit::check_fit;
use std::result::Result;

/// Like `fit_check`, with `cow_extra` bytes held twice during copy-on-write added.
pub(crate) fn fit_check_cow(
    caps: &ArenaCapacities,
    cow_extra: u64,
    free: u64,
    headroom: u64,
) -> Result<(), BudgetError> {
    check_fit(caps.device_need().saturating_add(cow_extra), free, headroom)
}

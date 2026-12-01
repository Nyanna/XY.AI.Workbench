use crate::d::load_plan::LoadPlan;
use std::ops::FnMut;
use std::result::Result::Ok;
use std::result::Result;

/// Runs the plans in order and stops at the first error.
pub(crate) fn execute_plans<E>(
    plans: &[LoadPlan],
    mut exec: impl FnMut(&LoadPlan) -> Result<u64, E>,
) -> Result<u64, E> {
    let mut total = 0u64;
    for plan in plans {
        total = total.saturating_add(exec(plan)?);
    }
    Ok(total)
}

#[cfg(test)]
#[path = "test/execute_plans.rs"]
mod tests;

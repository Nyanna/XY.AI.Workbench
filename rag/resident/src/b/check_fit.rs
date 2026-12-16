use crate::a::budget_error::BudgetError;
use crate::a::budget_error::BudgetError::DoesNotFit;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn check_fit(requested: u64, free: u64, headroom: u64) -> Result<(), BudgetError> {
    let usable = free.saturating_sub(headroom);
    if requested <= usable {
        Ok(())
    } else {
        Err(DoesNotFit { requested, usable })
    }
}

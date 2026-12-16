use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget_error::BudgetError;
use crate::b::backend_error_memory::BackendErrorMemory::Budget;
use std::convert::From;

impl From<BudgetError> for BackendErrorMemory {
    fn from(e: BudgetError) -> Self {
        Budget(e)
    }
}

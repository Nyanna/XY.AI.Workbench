use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget_error::BudgetError;
use std::convert::From;
use crate::b::backend_error_memory::BackendErrorMemory::Budget;

impl From<BudgetError> for BackendErrorMemory {
    fn from(e: BudgetError) -> Self {
        Budget(e)
    }
}

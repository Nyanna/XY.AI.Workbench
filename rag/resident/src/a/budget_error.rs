use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BudgetError {
    MemoryQueryFailed { reason: String },
    DoesNotFit { requested: u64, usable: u64 },
}

#[cfg(test)]
#[path = "test/budget_error.rs"]
mod tests;

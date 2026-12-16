use crate::a::budget_error::BudgetError::DoesNotFit;
use crate::a::budget_error::BudgetError::MemoryQueryFailed;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::budget_error::BudgetError;
use std::fmt;

impl Display for BudgetError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            MemoryQueryFailed { reason } => {
                write!(f, "memory query failed: {reason}")
            }
            DoesNotFit { requested, usable } => {
                write!(
                    f,
                    "does not fit: requested {requested} bytes, usable {usable} bytes"
                )
            }
        }
    }
}

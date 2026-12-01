use crate::a::budget_error::BudgetError;
use std::fmt;

impl fmt::Display for BudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BudgetError::MemoryQueryFailed { reason } => {
                write!(f, "memory query failed: {reason}")
            }
            BudgetError::DoesNotFit { requested, usable } => {
                write!(
                    f,
                    "does not fit: requested {requested} bytes, usable {usable} bytes"
                )
            }
        }
    }
}

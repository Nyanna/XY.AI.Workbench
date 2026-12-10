use crate::g::iteration_outcome::IterationOutcome;
use std::default::Default;

pub(crate) fn worked() -> IterationOutcome {
    IterationOutcome { claimed: 1, ..IterationOutcome::default() }
}

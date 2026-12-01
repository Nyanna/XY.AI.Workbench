use crate::g::iteration_outcome::IterationOutcome;
use std::default::Default;

pub(crate) fn outcome(claimed: usize) -> IterationOutcome {
    IterationOutcome {
        claimed,
        ..IterationOutcome::default()
    }
}

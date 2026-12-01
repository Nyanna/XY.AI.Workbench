use crate::g::iteration_outcome::IterationOutcome;
use std::default::Default;

pub(crate) fn hitBackpressure() -> IterationOutcome {
    IterationOutcome {
        claimed: 1,
        ..Default::default()
    }
}

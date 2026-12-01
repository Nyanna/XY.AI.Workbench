use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use std::default::Default;
use std::vec::Vec;

pub(crate) fn idleBackpressure(notices: Vec<IdleNotice>) -> IterationOutcome {
    IterationOutcome {
        idle: notices,
        ..Default::default()
    }
}

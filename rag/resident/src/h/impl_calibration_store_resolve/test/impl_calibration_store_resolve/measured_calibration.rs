use crate::b::outcome::Outcome;
use std::time::Duration;
use crate::b::outcome::Outcome::Measured;

pub(crate) fn measuredCalibration(stable: bool) -> Outcome {
    Measured {
        time: Duration::from_micros(100),
        deviation: 0.0,
        stable,
        samples: 3,
        uncertainty: 0.0,
    }
}

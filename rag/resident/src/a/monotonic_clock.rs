use std::clone::Clone;
use std::marker::Copy;
use std::time::Instant;

/// Clock based on `Instant`; the epoch is the creation of the value.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MonotonicClock {
    pub(crate) epoch: Instant,
}

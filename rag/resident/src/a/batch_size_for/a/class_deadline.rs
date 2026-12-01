use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;
use std::option::Option;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ClassDeadline {
    pub(crate) max_batch_duration: Option<Duration>,
    pub(crate) cost_per_token: Duration,
}

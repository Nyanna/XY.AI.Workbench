use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EvictionPolicy {
    pub(crate) high: f64,
    pub(crate) low: f64,
    pub(crate) idle: Duration,
}

use crate::c::combination::Combination;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FrontPoint {
    pub(crate) combination: Combination,
    pub(crate) time: Duration,
    pub(crate) deviation: f64,
}

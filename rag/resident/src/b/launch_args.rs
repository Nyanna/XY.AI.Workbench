use crate::a::epoch::Epoch;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Kernel arguments of every normal launch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LaunchArgs {
    pub(crate) root: u64,
    pub(crate) epoch: Epoch,
}

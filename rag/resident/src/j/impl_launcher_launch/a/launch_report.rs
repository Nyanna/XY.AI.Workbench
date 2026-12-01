use crate::b::launch_args::LaunchArgs;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LaunchReport {
    pub(crate) args: LaunchArgs,
    pub(crate) productive: bool,
}

#[cfg(test)]
#[path = "test/launch_report.rs"]
mod tests;

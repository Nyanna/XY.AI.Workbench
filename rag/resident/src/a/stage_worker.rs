use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StageWorker {
    GpuResults,
    GpuFeed,
    CpuFeed,
    Expand,
}

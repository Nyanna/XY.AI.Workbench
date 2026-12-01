use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct WorkerReport {
    /// Number of operations executed (each one stage run with progress).
    pub(crate) operations: usize,
    /// Finished lanes handled.
    pub(crate) gpu_results: usize,
    /// Sum of `IterationOutcome::claimed` over all GPU and CPU feed calls.
    pub(crate) claimed: usize,
    /// Tasks taken by `expand_next`.
    pub(crate) expanded: usize,
}

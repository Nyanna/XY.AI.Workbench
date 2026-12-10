use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::a::resolved_hit::ResolvedHit;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

/// Hits in input order plus the number of dropped hits.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ResolutionHit {
    pub(crate) hits: Vec<ResolvedHit>,
    pub(crate) discarded: usize,
}

use crate::q::impl_batch_runner_for_gpu_index_write_runner::a::defer_reason::DeferReason;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::option::Option;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct SlotReport {
    pub(crate) writes_applied: usize,
    pub(crate) writes_skipped: usize,
    pub(crate) writes_failed: usize,
    pub(crate) writes_deferred: usize,
    pub(crate) progress_bytes: u64,
    pub(crate) defer_reason: Option<DeferReason>,
    pub(crate) hits_resolved: usize,
    pub(crate) hits_discarded: usize,
    pub(crate) hits_stale: usize,
    pub(crate) write_queue_depth: usize,
    pub(crate) hit_queue_depth: usize,
    pub(crate) update_queue_depth: usize,
    pub(crate) updates_applied: usize,
    pub(crate) retried_after_stale_mapping: bool,
    pub(crate) reclaimed: usize,
}

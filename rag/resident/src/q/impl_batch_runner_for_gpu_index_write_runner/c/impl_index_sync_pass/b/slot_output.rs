use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::a::resolved_hit::ResolvedHit;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::b::slot_report::SlotReport;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SlotOutput {
    pub(crate) hits: Vec<ResolvedHit>,
    pub(crate) report: SlotReport,
}

#[cfg(test)]
#[path = "test/slot_output.rs"]
mod tests;

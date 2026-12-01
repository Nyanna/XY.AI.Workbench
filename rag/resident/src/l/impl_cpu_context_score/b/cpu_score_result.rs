use crate::l::impl_cpu_context_score::a::cpu_scored::CpuScored;
use crate::a::entry_id::EntryId;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::vec::Vec;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CpuScoreResult {
    /// Request order, one per scorable entry; not sorted.
    pub(crate) scored: Vec<CpuScored>,
    /// Entries that are not in the index.
    pub(crate) absent: Vec<EntryId>,
    /// Entries whose vector length differs from the index vector size.
    pub(crate) malformed: Vec<EntryId>,
}

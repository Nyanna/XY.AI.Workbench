use crate::a::entry_id::EntryId;
use crate::e::gpu_manager_error::GpuManagerError;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::vec::Vec;

#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct EnsureReport {
    /// Newly placed, ascending.
    pub(crate) loaded: Vec<EntryId>,
    /// Resident, or placed and waiting for their bind; ascending.
    pub(crate) already_resident: Vec<EntryId>,
    pub(crate) absent_in_index: Vec<EntryId>,
    pub(crate) failed: Vec<(EntryId, GpuManagerError)>,
    /// Sum of slot bytes written.
    pub(crate) bytes_moved: u64,
    /// Reported to the `LoadedQueue`, not yet published.
    pub(crate) segments_created: usize,
}

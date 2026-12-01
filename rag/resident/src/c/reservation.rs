use crate::a::addr::Addr;
use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::a::slot_kernel::SlotKernel;
use std::ops::Range;
use std::option::Option;

/// Pre-assigned slot. Invisible until committed.
#[derive(Debug)]
pub(crate) struct Reservation {
    pub(crate) slot: SlotKernel,
    pub(crate) entry: EntryRef,
    pub(crate) tokens: u32,
    pub(crate) centroid: Option<CentroidId>,
    /// Device address of the slot start.
    pub(crate) addr: Addr,
    /// Absolute byte range of the slot in the arena offset space.
    pub(crate) target: Range<u64>,
    pub(crate) writer_id: u64,
}

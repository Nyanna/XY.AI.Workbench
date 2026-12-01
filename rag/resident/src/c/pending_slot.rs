use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use std::clone::Clone;
use std::marker::Copy;
use std::option::Option;
use std::time::Instant;

#[derive(Clone, Copy)]
pub(crate) struct PendingSlot {
    pub(crate) entry: EntryRef,
    pub(crate) tokens: u32,
    pub(crate) centroid: Option<CentroidId>,
    pub(crate) queued: bool,
    pub(crate) reserved_at: Instant,
}

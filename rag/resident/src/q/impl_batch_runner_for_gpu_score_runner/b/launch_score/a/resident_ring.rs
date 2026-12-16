use crate::b::ring_entry::RingEntry;
use std::vec::Vec;

/// The resident entries of the RAM index in id order and the number of entries that are not
/// resident.
pub(crate) struct ResidentRing {
    pub(crate) entries: Vec<RingEntry>,
    pub(crate) dropped: usize,
}

use crate::b::binding::Binding;
use crate::a::entry_id::EntryId;
use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

/// A loaded segment: region, slot assignment and bindings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LoadedSegmentDeviceTransfer {
    /// Arena `IndexSegments` (direct copy, gather) or `MappedHost` (mapping).
    pub(crate) region: RegionHandle,
    /// Ascending; slot `i` holds `entries[i]`.
    pub(crate) entries: Vec<EntryId>,
    /// `entries.len() + 1` absolute arena offsets; slot `i` is `[bounds[i], bounds[i + 1])`, the
    /// last value is the end marker and `bounds[0] == region.offset()`.
    pub(crate) bounds: Vec<u64>,
    /// Only entries with a known stamp, ascending by slot.
    pub(crate) bindings: Vec<Binding>,
}

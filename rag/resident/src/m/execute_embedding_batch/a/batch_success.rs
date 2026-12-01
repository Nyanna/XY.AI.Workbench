use crate::c::segment::Segment;
use crate::c::used_range::UsedRange;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct BatchSuccess {
    /// From `end`, in assignment order (one entry per step).
    pub(crate) ranges: Vec<UsedRange>,
    /// Reserved segments in assignment order; owned by the caller afterwards.
    pub(crate) regions: Vec<Segment>,
    /// Number of partial answers (not an error).
    pub(crate) partials: u32,
    /// `hits` of the final `Hits` answer.
    pub(crate) hits: u64,
}

use crate::c::segment::Segment;

/// Bump allocation inside one segment for a single writer.
#[derive(Debug)]
pub(crate) struct BumpSegment {
    pub(crate) segment: Segment,
    pub(crate) cursor: u64,
}

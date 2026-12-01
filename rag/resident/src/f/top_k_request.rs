use crate::e::doc_segment::DocSegment;
use crate::b::doc_source::DocSource;
use crate::a::segment_id::SegmentId;
use std::ops::Range;

pub(crate) struct TopKRequest<'a> {
    pub(crate) src: &'a dyn DocSource,
    pub(crate) segment: SegmentId,
    pub(crate) docs: DocSegment<'a>,
    pub(crate) range: Range<u32>,
    pub(crate) queries: &'a [&'a [f32]],
    pub(crate) dim: usize,
    pub(crate) k: usize,
}

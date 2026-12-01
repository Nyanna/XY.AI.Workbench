use crate::b::ram_source::RamSource;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_reference::SEGReference;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use std::iter::Iterator;
use std::option::Option::Some;

pub(crate) fn sourceReference(slots: usize) -> RamSource {
    let mut src = RamSource::new(1).unwrap();
    src.insert_segment(SEGReference, (0..slots).map(|_| Some(vec![0.0f32])).collect()).unwrap();
    src
}

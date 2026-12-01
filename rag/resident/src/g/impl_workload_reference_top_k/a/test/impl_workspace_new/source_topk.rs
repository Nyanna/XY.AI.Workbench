use crate::b::ram_source::RamSource;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_topk::SEGTopk;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use std::option::Option::Some;

/// Slot `i` holds one 1-dim vector, so its byte offset is `4 * i`.
pub(crate) fn sourceTopk(slots: usize) -> RamSource {
    let mut src = RamSource::new(1).unwrap();
    src.insert_segment(SEGTopk, vec![Some(vec![0.0]); slots]).unwrap();
    src
}

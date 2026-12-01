use crate::b::ram_source::RamSource;
use crate::c::range_scorer::RangeScorer;
use crate::a::segment_id::SegmentId;
use crate::c::top_k_error::TopKError;
use crate::a::workspace::Workspace;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::source_topk::sourceTopk;

#[test]
fn unknown_segment_accepts_only_empty_range() {
    let src = sourceTopk(1);
    let mut rs = RangeScorer::new(1, 1);
    rs.add_range(&src, SegmentId(1), Workspace::new(0, 0), &[]).unwrap();
    assert!(rs
        .add_range(&src, SegmentId(1), Workspace::new(0, 1), &[1.0])
        .is_err());
}

use crate::a::hit_topk::HitTopk;
use crate::b::ram_source::RamSource;
use crate::c::range_scorer::RangeScorer;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_topk::SEGTopk;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use crate::c::top_k_error::TopKError;
use crate::a::workspace::Workspace;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::off_topk::offTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::pairs::pairs;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::source_topk::sourceTopk;
use std::ops::Index;
use std::option::Option::Some;

#[test]
fn multiple_ranges_and_segments_accumulate() {
    let mut src = sourceTopk(4);
    src.insert_segment(SegmentId(8), vec![Some(vec![0.0]); 2]).unwrap();
    let mut rs = RangeScorer::new(1, 3);
    rs.add_range(&src, SEGTopk, Workspace::new(0, 2), &[1.0, 5.0]).unwrap();
    rs.add_range(&src, SegmentId(8), Workspace::new(0, 2), &[5.0, 4.0])
        .unwrap();
    rs.add_range(&src, SEGTopk, Workspace::new(2, 4), &[3.0, 2.0]).unwrap();
    assert_eq!(
        pairs(&rs.into_results()[0]),
        vec![(offTopk(0), 5.0), (offTopk(1), 5.0), (offTopk(1), 4.0)]
    );
}

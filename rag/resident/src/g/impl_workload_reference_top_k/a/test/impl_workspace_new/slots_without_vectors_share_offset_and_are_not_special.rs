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
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::pairs::pairs;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn slots_without_vectors_share_offset_and_are_not_special() {
    let mut src = RamSource::new(1).unwrap();
    src.insert_segment(SEGTopk, vec![Some(vec![0.0]), None, Some(vec![0.0])])
        .unwrap();
    let mut rs = RangeScorer::new(1, 3);
    rs.add_range(&src, SEGTopk, Workspace::new(0, 3), &[1.0, 2.0, 3.0])
        .unwrap();
    assert_eq!(
        pairs(&rs.into_results()[0]),
        vec![(4, 3.0), (4, 2.0), (0, 1.0)]
    );
}

use crate::a::hit_topk::HitTopk;
use crate::b::ram_source::RamSource;
use crate::c::range_scorer::RangeScorer;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::seg_topk::SEGTopk;
use crate::a::segment_id::SegmentId;
use crate::c::top_k_error::TopKError;
use crate::a::workspace::Workspace;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::source_topk::sourceTopk;
use std::ops::Index;
use std::result::Result::Err;

#[test]
fn merge_rejects_mismatch_and_keeps_state() {
    let src = sourceTopk(2);
    let mut a = RangeScorer::new(1, 2);
    a.add_range(&src, SEGTopk, Workspace::new(0, 2), &[1.0, 2.0]).unwrap();
    assert_eq!(
        a.merge(RangeScorer::new(1, 3)),
        Err(TopKError::Mismatch { what: "k" })
    );
    assert_eq!(
        a.merge(RangeScorer::new(2, 2)),
        Err(TopKError::Mismatch {
            what: "query count"
        })
    );
    assert_eq!(a.num_queries(), 1);
    assert_eq!(a.k(), 2);
    assert_eq!(a.into_results()[0].len(), 2);
}

use crate::d::bench_error::BenchError;
use crate::a::hit_topk::HitTopk;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::a::impl_workload_queries::tests::small_cfg::small_cfg;
use std::ops::Index;
use std::result::Result::Err;

#[test]
fn reference_shapes_and_limits() {
    let w = Workload::build(small_cfg(3)).unwrap();
    assert_eq!(w.reference_scores(2).unwrap().len(), 100);
    assert!(w.reference_scores(0).unwrap().is_empty());
    assert_eq!(
        w.reference_scores(7),
        Err(BenchError::TooManyQueries { requested: 7, max: 6 })
    );
    let top = w.reference_top_k(2).unwrap();
    assert_eq!(top.len(), 2);
    assert_eq!(top[0].len(), 3);
    let first = w.reference_scores(1).unwrap();
    let both = w.reference_scores(2).unwrap();
    assert_eq!(&both[..50], &first[..]);
}

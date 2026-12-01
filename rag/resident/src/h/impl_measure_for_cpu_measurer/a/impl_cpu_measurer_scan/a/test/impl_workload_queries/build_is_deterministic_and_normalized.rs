use crate::d::bench_error::BenchError;
use crate::b::query_batch::QueryBatch;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::f::assess::a::norm::norm;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::a::impl_workload_queries::tests::small_cfg::small_cfg;

#[test]
fn build_is_deterministic_and_normalized() {
    let a = Workload::build(small_cfg(7)).unwrap();
    let b = Workload::build(small_cfg(7)).unwrap();
    for i in 0..6 {
        assert_eq!(a.queries().data(i), b.queries().data(i));
        let n = norm(a.queries().data(i).unwrap());
        assert!((n - 1.0).abs() < 1e-5);
    }
    assert_eq!(a.reference_scores(6).unwrap(), b.reference_scores(6).unwrap());
    let c = Workload::build(small_cfg(8)).unwrap();
    assert_ne!(a.queries().data(0), c.queries().data(0));
}

use crate::d::bench_error::BenchError;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::a::impl_workload_queries::tests::small_cfg::small_cfg;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn build_rejects_invalid_and_non_unique() {
    let mut cfg = small_cfg(1);
    cfg.docs = 0;
    assert!(matches!(Workload::build(cfg), Err(BenchError::InvalidConfig { .. })));
    let cfg = WorkloadConfig { seed: 1, docs: 5, dim: 1, max_queries: 1, top_k: 1 };
    assert_eq!(Workload::build(cfg).err(), Some(BenchError::CannotBuildUnique { what: "documents" }));
}

use crate::c::assessment::Assessment;
use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use crate::a::row_metrics::RowMetrics;
use crate::b::validity::Validity;
use crate::a::validity_kind::ValidityKind;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::a::impl_workload_queries::tests::small_cfg::small_cfg;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::String;

#[test]
fn evaluate_paths() {
    let w = Workload::build(small_cfg(5)).unwrap();
    let cfg = DeviationConfig::new(1e-3).unwrap();
    let reference = w.reference_scores(3).unwrap();
    let ok = w.evaluate(3, Ok(&reference), &cfg).unwrap();
    assert_eq!(ok.validity.kind, ValidityKind::Valid);
    assert_eq!(ok.rows.len(), 3);
    let failed = w.evaluate(3, Err(String::new()), &cfg).unwrap();
    assert_eq!(failed.validity.kind, ValidityKind::ExecutionFailed);
    assert_eq!(failed.validity.text, "execution failed");
    let empty = w.evaluate(0, Ok(&[]), &cfg).unwrap();
    assert_eq!(empty.validity.kind, ValidityKind::Degenerate);
    assert!(matches!(
        w.evaluate(7, Ok(&reference), &cfg),
        Err(BenchError::TooManyQueries { .. })
    ));
}

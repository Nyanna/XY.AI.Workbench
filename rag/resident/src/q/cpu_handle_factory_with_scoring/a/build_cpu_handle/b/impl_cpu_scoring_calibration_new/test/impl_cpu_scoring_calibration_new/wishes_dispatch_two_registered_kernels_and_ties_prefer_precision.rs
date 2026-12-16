use crate::a::compensated::COMPENSATED;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::h::cpu_scoring_calibration::CpuScoringCalibration;
use crate::o::similarity_step_with::a::cpu_scoring_dispatch::CpuScoringDispatch;
use crate::a::fp32::FP32;
use crate::a::max_deviation_cpu::MAX_DEVIATIONCpu;
use crate::a::precision::Precision;
use crate::g::impl_measure_for_cpu_scoring_measure::a::cosine_wide::cosine_wide;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::b::impl_cpu_scoring_calibration_new::impl_cpu_scoring_calibration_new::tests::install::install;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::b::impl_cpu_scoring_calibration_new::impl_cpu_scoring_calibration_new::tests::scorer_cpu::scorerCpu;
use std::fs::remove_dir_all;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;

#[test]
fn wishes_dispatch_two_registered_kernels_and_ties_prefer_precision() {
    let (path, scorer) = scorerCpu();
    install(&scorer, MAX_DEVIATIONCpu / 2.0, true);
    let fast = scorer.select(Precision::FASTEST).unwrap();
    let precise = scorer.select(Precision::MOST_PRECISE).unwrap();
    assert_eq!(fast.name, FP32);
    assert_eq!(precise.name, COMPENSATED);
    assert_eq!(fast.eligible, 2);
    assert_eq!(precise.eligible, 2);
    assert_eq!(scorer.select(Precision::new(127)).unwrap().name, COMPENSATED);
    assert!(! Arc::ptr_eq(& fast.kernel, & precise.kernel));
    let query = [0.75, -0.5, 0.25, 0.5];
    let rows = [1.0, 0.5, 0.25, -0.5, 0.25, 1.0, -0.5, 0.0];
    for dispatch in [fast, precise] {
        let mut output = [f32::NAN; 2];
        dispatch.kernel.score(&query, &rows, query.len(), &mut output);
        for (score, row) in output.into_iter().zip(rows.chunks_exact(query.len())) {
            assert!((score - cosine_wide(& query, row)).abs() <= MAX_DEVIATIONCpu as f32);
        }
    }
    remove_dir_all(path).unwrap();
}

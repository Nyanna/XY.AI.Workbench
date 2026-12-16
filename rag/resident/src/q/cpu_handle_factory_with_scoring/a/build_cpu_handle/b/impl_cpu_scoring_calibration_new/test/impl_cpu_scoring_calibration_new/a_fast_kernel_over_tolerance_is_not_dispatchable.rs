use crate::a::compensated::COMPENSATED;
use crate::h::cpu_scoring_calibration::CpuScoringCalibration;
use crate::o::similarity_step_with::a::cpu_scoring_dispatch::CpuScoringDispatch;
use crate::a::max_deviation_cpu::MAX_DEVIATIONCpu;
use crate::a::precision::Precision;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::b::impl_cpu_scoring_calibration_new::impl_cpu_scoring_calibration_new::tests::install::install;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::b::impl_cpu_scoring_calibration_new::impl_cpu_scoring_calibration_new::tests::scorer_cpu::scorerCpu;
use std::fs::remove_dir_all;

#[test]
fn a_fast_kernel_over_tolerance_is_not_dispatchable() {
    let (path, scorer) = scorerCpu();
    install(&scorer, MAX_DEVIATIONCpu * 2.0, false);
    for wish in [Precision::FASTEST, Precision::MOST_PRECISE] {
        let selected = scorer.select(wish).unwrap();
        assert_eq!(selected.eligible, 1);
        assert_eq!(selected.name, COMPENSATED);
        assert_ne!(selected.position, Precision::FASTEST);
    }
    remove_dir_all(path).unwrap();
}

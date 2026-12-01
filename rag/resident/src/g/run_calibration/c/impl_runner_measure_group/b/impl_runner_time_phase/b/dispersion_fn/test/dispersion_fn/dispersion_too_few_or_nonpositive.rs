use crate::a::dispersion::Dispersion;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::dispersion_fn::dispersion_fn::dispersion;

#[test]
fn dispersion_too_few_or_nonpositive() {
    for k in [Dispersion::CoefficientOfVariation, Dispersion::TrimmedRange] {
        assert!(dispersion(&[1.0, 2.0], k).is_infinite());
        assert!(dispersion(&[1.0, 2.0, f64::NAN], k).is_infinite());
        assert!(dispersion(&[-1.0, -2.0, -3.0], k).is_infinite());
        assert!(dispersion(&[0.0, 0.0, 0.0], k).is_infinite());
        assert_eq!(dispersion(&[2.0, 2.0, 2.0], k), 0.0);
    }
}

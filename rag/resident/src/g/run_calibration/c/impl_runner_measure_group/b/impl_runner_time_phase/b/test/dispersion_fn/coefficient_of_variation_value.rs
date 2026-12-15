use crate::a::dispersion::Dispersion;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::dispersion_fn::dispersion;
use crate::a::dispersion::Dispersion::CoefficientOfVariation;

#[test]
fn coefficient_of_variation_value() {
    let d = dispersion(&[1.0, 2.0, 3.0], CoefficientOfVariation);
    assert!((d - 0.5).abs() < 1e-12);
}

use crate::c::calibration_config::CalibrationConfig;
use crate::a::dispersion::Dispersion;
use crate::g::run_calibration::a::runner::Runner;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::dispersion_fn::dispersion_fn::dispersion;

impl<'a> Runner<'a> {
    pub(crate) fn is_stable(&self, series: &[f64]) -> bool {
        series.len() >= self.cfg.min_repeats
            && crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::dispersion_fn::dispersion_fn::dispersion(series, self.cfg.dispersion)
                <= self.cfg.stability_threshold
    }
}

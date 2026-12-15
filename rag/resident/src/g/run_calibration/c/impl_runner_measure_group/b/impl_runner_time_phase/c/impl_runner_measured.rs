use crate::c::calibration_config::CalibrationConfig;
use crate::a::discard_reason::DiscardReason;
use crate::a::dispersion::Dispersion;
use crate::b::outcome::Outcome;
use crate::g::run_calibration::a::runner::Runner;
use crate::a::skip_reason::SkipReason;
use crate::g::run_calibration::c::impl_runner_measure_group::a::slot_calibration::SlotCalibration;
use crate::g::run_calibration::c::impl_runner_measure_group::b::impl_runner_time_phase::b::dispersion_fn::dispersion;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use std::time::Duration;
use crate::a::discard_reason::DiscardReason::Other;
use crate::a::skip_reason::SkipReason::DeviceUnavailable;
use crate::b::outcome::Outcome::Discarded;
use crate::b::outcome::Outcome::Measured;
use crate::b::outcome::Outcome::Skipped;

impl<'a> Runner<'a> {
    pub(crate) fn measured(&self, s: &SlotCalibration, stable: bool) -> Outcome {
        if s.samples.is_empty() {
            return Skipped(DeviceUnavailable);
        }
        let time = self
            .estimate(&s.samples)
            .and_then(|e| Duration::try_from_secs_f64(e).ok());
        match time {
            Some(time) => {
                Measured {
                    time,
                    deviation: s.deviation,
                    stable,
                    samples: s.samples.len(),
                    uncertainty: {
                        let spread = dispersion(
                            &s.samples,
                            self.cfg.dispersion,
                        );
                        if spread.is_finite() {
                            spread
                        } else {
                            self.cfg.dominance_margin
                        }
                    },
                }
            }
            None => Discarded(Other("no samples".to_string())),
        }
    }
}

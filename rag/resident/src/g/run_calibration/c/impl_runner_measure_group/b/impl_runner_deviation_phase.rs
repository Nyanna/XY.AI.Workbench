use crate::d::calibration_backend::CalibrationBackend;
use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::c::combination::Combination;
use crate::a::counters::Counters;
use crate::a::discard_reason::DiscardReason;
use crate::b::outcome::Outcome;
use crate::a::probe_error::ProbeError;
use crate::g::run_calibration::a::runner::Runner;
use crate::a::skip_reason::SkipReason;
use crate::g::run_calibration::c::impl_runner_measure_group::a::slot_calibration::SlotCalibration;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl<'a> Runner<'a> {
    pub(crate) fn deviation_phase(
        &mut self,
        c: &Combination,
        slot: &mut SlotCalibration,
    ) -> Result<(), CalibrationError> {
        let backend = self.backend;
        let mut tries = 0usize;
        loop {
            if self.out_of_budget() {
                slot.result = Some(Outcome::Skipped(SkipReason::Budget));
                return Ok(());
            }
            tries += 1;
            self.counters.attempts += 1;
            match backend.deviation(c, &self.seq) {
                Ok(v) => {
                    if !v.is_finite() {
                        slot.result = Some(Outcome::Discarded(DiscardReason::NonFinite));
                    } else if v > self.cfg.max_deviation {
                        slot.result = Some(
                            Outcome::Discarded(DiscardReason::ExceedsMax),
                        );
                    } else {
                        slot.deviation = v;
                    }
                    return Ok(());
                }
                Err(ProbeError::Failed(m)) => {
                    slot.result = Some(Outcome::Discarded(DiscardReason::Failed(m)));
                    return Ok(());
                }
                Err(ProbeError::Rejected(m)) => {
                    slot.result = Some(Outcome::Discarded(DiscardReason::Other(m)));
                    return Ok(());
                }
                Err(ProbeError::Unavailable) => {
                    slot.result = Some(Outcome::Skipped(SkipReason::DeviceUnavailable));
                    return Ok(());
                }
                Err(ProbeError::Interrupted) => {
                    self.counters.interruptions += 1;
                    if tries >= self.cfg.max_attempts {
                        slot.result = Some(
                            Outcome::Discarded(
                                DiscardReason::Other("interrupted".to_string()),
                            ),
                        );
                        return Ok(());
                    }
                    self.pause();
                }
                Err(ProbeError::Fatal(m)) => return Err(CalibrationError::Backend(m)),
            }
        }
    }
}

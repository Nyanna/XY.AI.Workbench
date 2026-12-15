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
use crate::a::calibration_error::CalibrationError::Backend;
use crate::a::discard_reason::DiscardReason::ExceedsMax;
use crate::a::discard_reason::DiscardReason::NonFinite;
use crate::a::discard_reason::DiscardReason::Other;
use crate::a::probe_error::ProbeError::Fatal;
use crate::a::probe_error::ProbeError::Interrupted;
use crate::a::probe_error::ProbeError::Rejected;
use crate::a::probe_error::ProbeError::Unavailable;
use crate::a::skip_reason::SkipReason::Budget;
use crate::a::skip_reason::SkipReason::DeviceUnavailable;
use crate::b::outcome::Outcome::Discarded;
use crate::b::outcome::Outcome::Skipped;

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
                slot.result = Some(Skipped(Budget));
                return Ok(());
            }
            tries += 1;
            self.counters.attempts += 1;
            match backend.deviation(c, &self.seq) {
                Ok(v) => {
                    if !v.is_finite() {
                        slot.result = Some(Discarded(NonFinite));
                    } else if v > self.cfg.max_deviation {
                        slot.result = Some(
                            Discarded(ExceedsMax),
                        );
                    } else {
                        slot.deviation = v;
                    }
                    return Ok(());
                }
                Err(ProbeError::Failed(m)) => {
                    slot.result = Some(Discarded(DiscardReason::Failed(m)));
                    return Ok(());
                }
                Err(Rejected(m)) => {
                    slot.result = Some(Discarded(Other(m)));
                    return Ok(());
                }
                Err(Unavailable) => {
                    slot.result = Some(Skipped(DeviceUnavailable));
                    return Ok(());
                }
                Err(Interrupted) => {
                    self.counters.interruptions += 1;
                    if tries >= self.cfg.max_attempts {
                        slot.result = Some(
                            Discarded(
                                Other("interrupted".to_string()),
                            ),
                        );
                        return Ok(());
                    }
                    self.pause();
                }
                Err(Fatal(m)) => return Err(Backend(m)),
            }
        }
    }
}

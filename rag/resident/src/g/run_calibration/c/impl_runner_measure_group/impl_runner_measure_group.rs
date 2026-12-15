use crate::a::calibration_error::CalibrationError;
use crate::c::combination::Combination;
use crate::b::outcome::Outcome;
use crate::d::report_entry::ReportEntry;
use crate::g::run_calibration::a::runner::Runner;
use crate::a::skip_reason::SkipReason;
use crate::g::run_calibration::c::impl_runner_measure_group::a::slot_calibration::SlotCalibration;
use crate::a::stage_calibration::StageCalibration;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::skip_reason::SkipReason::Budget;
use crate::b::outcome::Outcome::Skipped;

impl<'a> Runner<'a> {
    pub(crate) fn measure_group(
        &mut self,
        group: &[Combination],
        stage: StageCalibration,
    ) -> Result<Vec<Outcome>, CalibrationError> {
        self.log.push(format!("group start: stage={:?} size={}", stage, group.len()));
        let mut slots: Vec<SlotCalibration> = group.iter().map(|_| SlotCalibration::new()).collect();
        for (c, slot) in group.iter().zip(slots.iter_mut()) {
            self.deviation_phase(c, slot)?;
        }
        self.time_phase(group, &mut slots)?;
        let outcomes: Vec<Outcome> = slots
            .into_iter()
            .map(|s| s.result.unwrap_or(Skipped(Budget)))
            .collect();
        for (c, o) in group.iter().zip(&outcomes) {
            self.entries
                .push(ReportEntry {
                    stage,
                    combination: c.clone(),
                    outcome: o.clone(),
                });
        }
        Ok(outcomes)
    }
}

use crate::c::combination::Combination;
use crate::b::outcome::Outcome;
use crate::d::report_entry::ReportEntry;
use crate::a::stage_calibration::StageCalibration;

pub(crate) fn entryCalibration(stage: StageCalibration, c: Combination, outcome: Outcome) -> ReportEntry {
    ReportEntry {
        stage,
        combination: c,
        outcome,
    }
}

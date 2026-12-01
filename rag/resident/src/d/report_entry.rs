use crate::c::combination::Combination;
use crate::b::outcome::Outcome;
use crate::a::stage_calibration::StageCalibration;
use std::clone::Clone;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReportEntry {
    pub(crate) stage: StageCalibration,
    pub(crate) combination: Combination,
    pub(crate) outcome: Outcome,
}

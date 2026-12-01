use crate::a::budget_status::BudgetStatus;
use crate::a::counters::Counters;
use crate::d::report_entry::ReportEntry;
use crate::e::summary_calibration::SummaryCalibration;
use crate::a::target_calibration::TargetCalibration;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::string::String;
use std::time::Duration;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CalibrationReport {
    pub(crate) target: TargetCalibration,
    pub(crate) entries: Vec<ReportEntry>,
    pub(crate) product_size: usize,
    pub(crate) budget: BudgetStatus,
    pub(crate) runtime: Duration,
    pub(crate) summary: SummaryCalibration,
    pub(crate) counters: Counters,
    pub(crate) log: Vec<String>,
}

#[cfg(test)]
#[path = "test/calibration_report.rs"]
mod tests;

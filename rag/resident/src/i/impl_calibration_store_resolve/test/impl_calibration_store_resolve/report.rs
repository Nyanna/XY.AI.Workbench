use crate::a::budget_status::BudgetStatus;
use crate::f::calibration_report::CalibrationReport;
use crate::a::counters::Counters;
use crate::d::front_point::FrontPoint;
use crate::d::report_entry::ReportEntry;
use crate::e::summary_calibration::SummaryCalibration;
use crate::a::target_calibration::TargetCalibration;
use std::convert::Into;
use std::default::Default;
use std::option::Option::None;
use std::time::Duration;
use std::vec::Vec;

pub(crate) fn report(entries: Vec<ReportEntry>, front: Vec<FrontPoint>) -> CalibrationReport {
    CalibrationReport {
        target: TargetCalibration {
            subengine: "cpu".into(),
            model_id: "m".into(),
        },
        entries,
        product_size: 0,
        budget: BudgetStatus {
            limit: None,
            elapsed: Duration::ZERO,
            exhausted: false,
        },
        runtime: Duration::ZERO,
        summary: SummaryCalibration {
            front,
            candidate_count: 0,
        },
        counters: Counters::default(),
        log: vec![],
    }
}

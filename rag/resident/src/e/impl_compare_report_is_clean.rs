use crate::d::compare_report::CompareReport;
use crate::c::deviation::Deviation;

impl CompareReport {
    pub(crate) fn is_clean(&self) -> bool {
        self.deviations.is_empty()
    }
}

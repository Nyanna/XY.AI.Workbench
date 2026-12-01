use crate::d::calibration_backend::CalibrationBackend;
use crate::c::calibration_config::CalibrationConfig;
use crate::a::counters::Counters;
use crate::d::report_entry::ReportEntry;
use std::string::String;
use std::time::Instant;
use std::vec::Vec;

pub(crate) struct Runner<'a> {
    pub(crate) backend: &'a dyn CalibrationBackend,
    pub(crate) cfg: &'a CalibrationConfig,
    pub(crate) seq: Vec<usize>,
    pub(crate) start: Instant,
    pub(crate) exhausted: bool,
    pub(crate) counters: Counters,
    pub(crate) entries: Vec<ReportEntry>,
    pub(crate) log: Vec<String>,
}

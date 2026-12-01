use crate::b::load_report::LoadReport;
use std::marker::Send;
use std::marker::Sync;

/// Read side used by the work allocation.
pub(crate) trait LoadReporting: Send + Sync {
    fn report(&self) -> LoadReport;
}

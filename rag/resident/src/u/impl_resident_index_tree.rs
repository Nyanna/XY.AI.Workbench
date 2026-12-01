use crate::t::index_report::IndexReport;
use crate::t::resident_error::ResidentError;
use crate::u::resident::Resident;
use std::path::Path;

impl Resident {
    pub fn index_tree(&self, index: &str, root: &Path) -> Result<IndexReport, ResidentError> {
        Err(ResidentError::Config("not wired".to_string()))
    }
}

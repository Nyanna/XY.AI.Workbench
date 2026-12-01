use crate::e::calibration_store::CalibrationStore;
use std::path::Path;

impl CalibrationStore {
    pub(crate) fn dir(&self) -> &Path {
        &self.dir
    }
}

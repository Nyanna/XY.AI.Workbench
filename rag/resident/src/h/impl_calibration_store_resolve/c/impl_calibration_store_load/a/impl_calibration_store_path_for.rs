use crate::e::calibration_store::CalibrationStore;
use crate::a::record_path::record_path;
use std::path::PathBuf;

impl CalibrationStore {
    pub(crate) fn path_for(&self, subengine: &str, model_id: &str) -> PathBuf {
        record_path(&self.dir, subengine, model_id)
    }
}

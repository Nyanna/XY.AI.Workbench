use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::b::persist_error::PersistError;
use crate::f::load_file::load_file::load_file;
use std::result::Result;

impl CalibrationStore {
    pub(crate) fn load(
        &self,
        subengine: &str,
        model_id: &str,
    ) -> Result<CalibrationRecord, PersistError> {
        load_file(&self.path_for(subengine, model_id))
    }
}

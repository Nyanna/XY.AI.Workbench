use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::b::persist_error::PersistError;
use crate::f::save_record::save_record::save_record;
use std::path::Path;
use std::result::Result;

impl CalibrationStore {
    pub(crate) fn save_at(
        dir: &Path,
        record: &CalibrationRecord,
    ) -> Result<(), PersistError> {
        save_record(dir, record)
    }
}

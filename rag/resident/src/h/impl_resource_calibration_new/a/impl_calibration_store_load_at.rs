use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::a::fingerprint::Fingerprint;
use crate::b::persist_error::PersistError;
use crate::f::load_file::load_file::load_file;
use crate::a::record_path::record_path;
use std::path::Path;
use std::result::Result;

impl CalibrationStore {
    pub(crate) fn load_at(
        dir: &Path,
        fingerprint: &Fingerprint,
    ) -> Result<CalibrationRecord, PersistError> {
        load_file(&record_path(dir, &fingerprint.subengine, &fingerprint.model_id))
    }
}

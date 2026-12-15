use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_store::CalibrationStore;
use crate::b::persist_error::PersistError;
use crate::h::impl_calibration_store_resolve::b::load_file::load_file::load_file;
use std::result::Result;
use std::path::Path;
use crate::a::fingerprint::Fingerprint;
use crate::a::record_path::record_path;
impl CalibrationStore {
    pub(crate) fn load(
        &self,
        subengine: &str,
        model_id: &str,
    ) -> Result<CalibrationRecord, PersistError> {
        load_file(&self.path_for(subengine, model_id))
    }
    pub(crate) fn load_at(
        dir: &Path,
        fingerprint: &Fingerprint,
    ) -> Result<CalibrationRecord, PersistError> {
        load_file(&record_path(dir, &fingerprint.subengine, &fingerprint.model_id))
    }
}

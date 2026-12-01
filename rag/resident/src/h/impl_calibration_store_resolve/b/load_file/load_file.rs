use crate::e::calibration_record::CalibrationRecord;
use crate::b::persist_error::PersistError;
use crate::h::impl_calibration_store_resolve::b::load_file::a::decode_record::decode_record::decode_record;
use std::cmp::PartialEq;
use std::fs;
use std::path::Path;
use std::result::Result;
use std::string::String;
use std::string::ToString;

pub(crate) fn load_file(path: &Path) -> Result<CalibrationRecord, PersistError> {
    let bytes = fs::read(path)
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                PersistError::NotFound
            } else {
                PersistError::Unreadable(e.to_string())
            }
        })?;
    let text = String::from_utf8(bytes)
        .map_err(|e| PersistError::Unreadable(e.to_string()))?;
    decode_record(&text)
        .ok_or_else(|| PersistError::Unreadable("no known keys".to_string()))
}

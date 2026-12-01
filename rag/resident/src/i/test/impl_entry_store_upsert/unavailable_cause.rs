use crate::g::impl_index_saver_save::a::save_error::SaveError;
use crate::g::impl_index_saver_save::a::save_outcome::SaveOutcome;
use std::path::Path;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;

pub(crate) fn unavailable_cause(result: Result<SaveOutcome, SaveError>, path: &Path) -> String {
    match result {
        Err(SaveError::Unavailable { path: p, cause }) => {
            assert_eq!(p, path);
            cause
        }
        other => panic!("expected Unavailable, got {other:?}"),
    }
}

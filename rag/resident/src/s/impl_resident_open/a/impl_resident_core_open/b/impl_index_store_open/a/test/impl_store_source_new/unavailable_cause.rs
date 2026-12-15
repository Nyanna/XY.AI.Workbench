use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use std::path::Path;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use crate::h::impl_index_store_save::a::save_error::SaveError::Unavailable;

pub(crate) fn unavailable_cause(result: Result<SaveOutcome, SaveError>, path: &Path) -> String {
    match result {
        Err(Unavailable { path: p, cause }) => {
            assert_eq!(p, path);
            cause
        }
        other => panic!("expected Unavailable, got {other:?}"),
    }
}

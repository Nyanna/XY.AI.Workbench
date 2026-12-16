use crate::c::weight_error::WeightError;
use crate::c::weight_error::WeightError::Io;
use std::io::Error;
use std::path::Path;
use std::string::ToString;

pub(crate) fn io_err(path: &Path, e: Error) -> WeightError {
    Io {
        path: path.to_path_buf(),
        reason: e.to_string(),
    }
}

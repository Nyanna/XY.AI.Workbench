use crate::c::weight_error::WeightError;
use crate::c::weight_error::WeightError::InvalidFormat;
use std::convert::Into;
use std::path::Path;
use std::string::String;

pub(crate) fn invalidWeight(path: &Path, reason: impl Into<String>) -> WeightError {
    InvalidFormat {
        path: path.to_path_buf(),
        reason: reason.into(),
    }
}

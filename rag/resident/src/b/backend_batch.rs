use crate::a::compute_error::ComputeError;
use std::string::ToString;

pub(crate) fn backendBatch(what: impl std::fmt::Display) -> ComputeError {
        ComputeError::Backend(what.to_string())
    }

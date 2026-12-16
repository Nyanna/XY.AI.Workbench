use crate::a::compute_error::ComputeError::Backend;
use std::fmt::Display;
use crate::a::compute_error::ComputeError;
use std::string::ToString;

pub(crate) fn backendBatch(what: impl Display) -> ComputeError {
        Backend(what.to_string())
    }

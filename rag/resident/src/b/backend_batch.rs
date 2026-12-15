use crate::a::compute_error::ComputeError;
use std::string::ToString;
use crate::a::compute_error::ComputeError::Backend;
use std::fmt::Display;

pub(crate) fn backendBatch(what: impl Display) -> ComputeError {
        Backend(what.to_string())
    }

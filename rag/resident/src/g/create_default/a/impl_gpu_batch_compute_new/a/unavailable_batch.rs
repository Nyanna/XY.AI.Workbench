use crate::a::compute_error::ComputeError;
use std::string::ToString;

pub(crate) fn unavailableBatch(what: impl std::fmt::Display) -> ComputeError {
        ComputeError::GpuUnavailable(what.to_string())
    }

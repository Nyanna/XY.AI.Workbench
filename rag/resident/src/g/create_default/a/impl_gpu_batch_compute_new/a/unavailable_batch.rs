use crate::a::compute_error::ComputeError;
use std::string::ToString;
use crate::a::compute_error::ComputeError::GpuUnavailable;
use std::fmt::Display;

pub(crate) fn unavailableBatch(what: impl Display) -> ComputeError {
        GpuUnavailable(what.to_string())
    }

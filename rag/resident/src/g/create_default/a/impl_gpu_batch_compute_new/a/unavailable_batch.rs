use crate::a::compute_error::ComputeError;
use crate::a::compute_error::ComputeError::GpuUnavailable;
use std::fmt::Display;
use std::string::ToString;

pub(crate) fn unavailableBatch(what: impl Display) -> ComputeError {
        GpuUnavailable(what.to_string())
    }

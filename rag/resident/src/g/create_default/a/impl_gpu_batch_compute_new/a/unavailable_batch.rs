use crate::a::compute_error::ComputeError;
use std::fmt::Display;
use std::string::ToString;

pub(crate) fn unavailableBatch(what: impl Display) -> ComputeError {
        GpuUnavailable(what.to_string())
    }

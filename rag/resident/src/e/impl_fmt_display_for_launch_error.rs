use crate::d::launch_error::LaunchError;
use crate::c::table_swap_error::TableSwapError;
use std::fmt;

impl fmt::Display for LaunchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LaunchError::NotAvailable { reason, .. } => {
                write!(f, "nicht verfügbar: {reason}")
            }
            LaunchError::Kernel(text) => write!(f, "kernel launch failed: {text}"),
            LaunchError::WarmUp(text) => write!(f, "warm-up failed: {text}"),
            LaunchError::Table(err) => write!(f, "table access failed: {err}"),
        }
    }
}

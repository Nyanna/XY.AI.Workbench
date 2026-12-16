use crate::d::launch_error::LaunchError::Kernel;
use crate::d::launch_error::LaunchError::NotAvailable;
use crate::d::launch_error::LaunchError::Table;
use crate::d::launch_error::LaunchError::WarmUp;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::d::launch_error::LaunchError;
use crate::c::table_swap_error::TableSwapError;
use std::fmt;

impl Display for LaunchError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NotAvailable { reason, .. } => {
                write!(f, "nicht verfügbar: {reason}")
            }
            Kernel(text) => write!(f, "kernel launch failed: {text}"),
            WarmUp(text) => write!(f, "warm-up failed: {text}"),
            Table(err) => write!(f, "table access failed: {err}"),
        }
    }
}

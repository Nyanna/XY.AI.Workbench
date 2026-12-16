use crate::b::persist_error::PersistError::Calibration;
use crate::b::persist_error::PersistError::Io;
use crate::b::persist_error::PersistError::NoProfiles;
use crate::b::persist_error::PersistError::NotFound;
use crate::b::persist_error::PersistError::Pool;
use crate::b::persist_error::PersistError::Unreadable;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::calibration_error::CalibrationError;
use crate::b::persist_error::PersistError;
use std::fmt;

impl Display for PersistError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NotFound => write!(f, "calibration file not found"),
            Unreadable(m) => write!(f, "calibration file unreadable: {m}"),
            Io(m) => write!(f, "calibration i/o error: {m}"),
            Pool(m) => write!(f, "background pool error: {m}"),
            Calibration(e) => write!(f, "calibration failed: {e}"),
            NoProfiles => write!(f, "calibration produced no profile"),
        }
    }
}

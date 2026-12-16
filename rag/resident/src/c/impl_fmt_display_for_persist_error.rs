use crate::a::calibration_error::CalibrationError;
use crate::b::persist_error::PersistError;
use std::fmt;

impl fmt::Display for PersistError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PersistError::NotFound => write!(f, "calibration file not found"),
            PersistError::Unreadable(m) => write!(f, "calibration file unreadable: {m}"),
            PersistError::Io(m) => write!(f, "calibration i/o error: {m}"),
            PersistError::Pool(m) => write!(f, "background pool error: {m}"),
            PersistError::Calibration(e) => write!(f, "calibration failed: {e}"),
            PersistError::NoProfiles => write!(f, "calibration produced no profile"),
        }
    }
}

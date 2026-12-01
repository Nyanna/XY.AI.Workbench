use crate::a::calibration_error::CalibrationError;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PersistError {
    NotFound,
    Unreadable(String),
    Io(String),
    Pool(String),
    Calibration(CalibrationError),
    NoProfiles,
}

use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CalibrationStatus {
    Cached,
    StaleModel,
    Measured,
}

use crate::c::combination::Combination;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MissingResolution {
    Fallback(Combination),
    CalibrateCommand,
}

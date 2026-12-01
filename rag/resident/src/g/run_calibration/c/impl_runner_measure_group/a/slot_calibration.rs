use crate::b::outcome::Outcome;
use std::option::Option;
use std::time::Instant;
use std::vec::Vec;

pub(crate) struct SlotCalibration {
    pub(crate) samples: Vec<f64>,
    pub(crate) ratios: Vec<f64>,
    pub(crate) attempts: usize,
    pub(crate) first: Option<Instant>,
    pub(crate) deviation: f64,
    pub(crate) result: Option<Outcome>,
}

use crate::d::front_point::FrontPoint;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SummaryCalibration {
    pub(crate) front: Vec<FrontPoint>,
    pub(crate) candidate_count: usize,
}

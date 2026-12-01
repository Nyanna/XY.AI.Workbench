use crate::c::deviation::Deviation;
use crate::a::hit_topk::HitTopk;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CompareReport {
    pub(crate) candidate: Vec<Vec<HitTopk>>,
    pub(crate) reference: Vec<Vec<HitTopk>>,
    pub(crate) deviations: Vec<Deviation>,
}

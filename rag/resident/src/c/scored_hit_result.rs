use crate::b::hit_result::HitResult;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ScoredHitResult {
    pub(crate) scored_count: usize,
    pub(crate) dropped_count: usize,
    pub(crate) hits: Vec<HitResult>,
}

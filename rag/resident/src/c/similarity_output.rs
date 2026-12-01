use crate::b::hit_result::HitResult;
use std::clone::Clone;
use std::default::Default;
use std::vec::Vec;

#[derive(Debug, Clone, Default)]
pub(crate) struct SimilarityOutput {
    pub(crate) per_query: Vec<Vec<HitResult>>,
}

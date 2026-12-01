use crate::e::similarity_params::SimilarityParams;
use std::clone::Clone;
use std::vec::Vec;

/// Data of a similarity task: query vectors plus params.
#[derive(Debug, Clone)]
pub(crate) struct SimilarityJob {
    pub(crate) queries: Vec<Vec<f32>>,
    pub(crate) params: SimilarityParams,
}

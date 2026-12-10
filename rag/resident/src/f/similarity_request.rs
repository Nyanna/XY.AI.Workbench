use crate::e::similarity_params::SimilarityParams;

/// A Similarity step's query vector with the parameters it scores by; every candidate is wanted
/// (`top_k` is unbounded), the TopK step trims.
pub(crate) struct SimilarityRequest<'a> {
    pub(crate) query: &'a [f32],
    pub(crate) params: SimilarityParams,
}

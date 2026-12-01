use crate::a::index_id::IndexId;
use crate::e::similarity_params::SimilarityParams;

pub(crate) fn paramsSimilarityReport(top_k: usize) -> SimilarityParams {
    SimilarityParams::new(IndexId::new("7")).with_top_k(top_k)
}

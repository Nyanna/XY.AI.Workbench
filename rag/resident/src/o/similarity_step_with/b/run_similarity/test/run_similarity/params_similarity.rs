use crate::a::index_id::IndexId;
use crate::e::similarity_params::SimilarityParams;

pub(crate) fn paramsSimilarity() -> SimilarityParams {
    SimilarityParams::new(IndexId::new("1"))
}

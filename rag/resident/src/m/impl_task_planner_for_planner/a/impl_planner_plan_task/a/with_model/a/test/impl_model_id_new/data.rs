use crate::d::embedding_task::EmbeddingTask;
use crate::i::text_query_fn::a::similarity_job::SimilarityJob;
use std::clone::Clone;

#[derive(Debug, Clone)]
pub(crate) enum Data {
    Embed(EmbeddingTask),
    Sim(SimilarityJob),
    Num(u32),
}

use crate::d::embedding_task::EmbeddingTask;
use crate::b::report_config::ReportConfig;
use crate::e::similarity_params::SimilarityParams;
use std::clone::Clone;
use std::string::String;
use std::vec::Vec;

/// Task kind with the data needed for preparing input and result.
#[derive(Clone)]
pub(crate) enum ChainKind {
    Embedding(EmbeddingTask),
    Similarity {
        queries: Vec<Vec<f32>>,
        params: SimilarityParams,
        report: ReportConfig,
    },
    Inference { query: String, passage: String },
}

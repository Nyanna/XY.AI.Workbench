use crate::d::embedding_task::EmbeddingTask;
use crate::a::index_id::IndexId;
use crate::f::similarity_spec::SimilaritySpec;
use std::clone::Clone;
use std::option::Option;
use std::string::String;

#[non_exhaustive]
#[derive(Clone)]
pub(crate) enum TaskSpec {
    /// `task.target` is ignored; writing into the index depends only on `target_index`.
    Embedding { task: EmbeddingTask, target_index: Option<IndexId> },
    Similarity(SimilaritySpec),
    Other { kind: String },
}

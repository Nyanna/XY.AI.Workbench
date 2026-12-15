use crate::f::chain_kind::ChainKind;
use crate::d::embedding_task::EmbeddingTask;
use crate::f::chain_kind::ChainKind::Embedding;
use crate::f::chain_kind::ChainKind::Inference;
use crate::f::chain_kind::ChainKind::Similarity;

impl ChainKind {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Embedding(_) => "embedding",
            Similarity { .. } => "similarity",
            Inference { .. } => "inference",
        }
    }
}

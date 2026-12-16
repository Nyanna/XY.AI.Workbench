use crate::f::chain_kind::ChainKind;
use crate::d::embedding_task::EmbeddingTask;

impl ChainKind {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            ChainKind::Embedding(_) => "embedding",
            ChainKind::Similarity { .. } => "similarity",
            ChainKind::Inference { .. } => "inference",
        }
    }
}

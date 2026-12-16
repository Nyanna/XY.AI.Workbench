use crate::a::backend_error_embedding::BackendErrorEmbedding;
use crate::b::embedding_error::EmbeddingError;
use crate::a::target_error::TargetError;
use std::fmt;

impl fmt::Display for EmbeddingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EmbeddingError::Backend(e) => write!(f, "embedding backend failed: {}", e.0),
            EmbeddingError::Target(e) => write!(f, "embedding target failed: {}", e.0),
            EmbeddingError::CountMismatch { expected, got } => {
                write!(f, "count mismatch: expected {expected}, got {got}")
            }
        }
    }
}

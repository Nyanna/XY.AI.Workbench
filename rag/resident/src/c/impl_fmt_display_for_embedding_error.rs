use crate::a::backend_error_embedding::BackendErrorEmbedding;
use crate::b::embedding_error::EmbeddingError;
use crate::a::target_error::TargetError;
use std::fmt;
use crate::b::embedding_error::EmbeddingError::Backend;
use crate::b::embedding_error::EmbeddingError::CountMismatch;
use crate::b::embedding_error::EmbeddingError::Target;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for EmbeddingError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Backend(e) => write!(f, "embedding backend failed: {}", e.0),
            Target(e) => write!(f, "embedding target failed: {}", e.0),
            CountMismatch { expected, got } => {
                write!(f, "count mismatch: expected {expected}, got {got}")
            }
        }
    }
}

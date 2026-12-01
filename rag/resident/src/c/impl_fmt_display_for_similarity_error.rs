use crate::b::similarity_error::SimilarityError;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use std::fmt;

impl fmt::Display for SimilarityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SimilarityError::EmptyQueryVector { query } => {
                write!(f, "query vector {} is empty", query)
            }
            SimilarityError::Source(e) => write!(f, "{}", e),
        }
    }
}

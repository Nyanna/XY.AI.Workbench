use crate::b::similarity_error::SimilarityError::EmptyQueryVector;
use crate::b::similarity_error::SimilarityError::Source;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::b::similarity_error::SimilarityError;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use std::fmt;

impl Display for SimilarityError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            EmptyQueryVector { query } => {
                write!(f, "query vector {} is empty", query)
            }
            Source(e) => write!(f, "{}", e),
        }
    }
}

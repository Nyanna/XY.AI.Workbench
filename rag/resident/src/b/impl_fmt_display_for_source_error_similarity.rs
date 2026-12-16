use crate::a::source_error_similarity::SourceErrorSimilarity;
use std::fmt;

impl fmt::Display for SourceErrorSimilarity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "candidate source error: {}", self.0)
    }
}

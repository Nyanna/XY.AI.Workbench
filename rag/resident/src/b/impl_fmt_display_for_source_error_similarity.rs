use crate::a::source_error_similarity::SourceErrorSimilarity;
use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for SourceErrorSimilarity {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "candidate source error: {}", self.0)
    }
}

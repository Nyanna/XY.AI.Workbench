use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use std::fmt;

impl Display for SourceErrorSimilarity {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "candidate source error: {}", self.0)
    }
}

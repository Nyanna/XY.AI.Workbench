use crate::a::normalize_error::NormalizeError;

impl std::fmt::Display for NormalizeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "normalization failed: {}", self.0)
    }
}

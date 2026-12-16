use crate::a::index_id::IndexId;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use std::fmt;

impl fmt::Display for ResidencyErrorResidency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResidencyErrorResidency::UnknownIndex(id) => {
                write!(f, "unknown index: {}", id.as_str())
            }
            ResidencyErrorResidency::AlreadyRegistered(id) => {
                write!(f, "index already registered: {}", id.as_str())
            }
            ResidencyErrorResidency::InvalidSpec => write!(f, "invalid index spec"),
            ResidencyErrorResidency::Backend(msg) => write!(f, "backend error: {msg}"),
        }
    }
}
